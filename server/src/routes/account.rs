//! Sign in/out, the current session, personal preferences, and invite /
//! password-reset links (made by an admin, opened by the employee).

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::SqlitePool;
use time::{Duration, OffsetDateTime};

use crate::AppState;
use crate::activity;
use crate::auth::{
    self, AdminUser, CurrentUser, Login, PeerIp, SessionKind, check_password_rules, client_ip,
    create_session, hash_password, parse_login, session_cookie, token_hash, verify_password,
};
use crate::error::{ApiError, ApiResult};
use crate::extract::JsonBody;
use crate::routes::public::logo_url;
use crate::routes::{business, ok};
use crate::timeutil::{fmt_ts, parse_ts};

pub const LINK_DAYS: i64 = 7;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/auth/login", post(login))
        .route("/auth/logout", post(logout))
        .route("/session", get(session))
        .route("/account", patch(update_account))
        .route("/account/password", post(change_password))
        .route("/links/{token}", get(link_info).post(use_link))
        .route("/users/{id}/links", post(create_link))
}

// ---- Session payload --------------------------------------------------------

#[derive(Serialize, sqlx::FromRow)]
pub struct UserInfo {
    pub id: i64,
    pub name: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub is_admin: bool,
    pub is_owner: bool,
    pub locale: Option<String>,
    pub theme: String,
    pub employee_id: Option<i64>,
}

#[derive(Serialize)]
pub struct BusinessInfo {
    pub name: String,
    pub logo_url: Option<String>,
    pub timezone: String,
    pub locale: String,
    pub location_count: i64,
    pub require_selfie: bool,
    pub validate_location: bool,
}

#[derive(Serialize)]
pub struct SetupStep {
    pub key: &'static str,
    pub state: &'static str,
}

#[derive(Serialize)]
pub struct SetupInfo {
    pub done: usize,
    pub total: usize,
    pub complete: bool,
    pub steps: Vec<SetupStep>,
}

#[derive(Serialize)]
pub struct SessionInfo {
    pub user: UserInfo,
    pub business: BusinessInfo,
    pub setup: SetupInfo,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
}

fn step_state(v: i64) -> &'static str {
    match v {
        1 => "done",
        2 => "skipped",
        _ => "todo",
    }
}

pub async fn setup_info(db: &SqlitePool) -> ApiResult<SetupInfo> {
    let b = business(db).await?;
    let steps = vec![
        SetupStep {
            key: "business",
            state: "done",
        },
        SetupStep {
            key: "admin",
            state: "done",
        },
        SetupStep {
            key: "location",
            state: step_state(b.step_location),
        },
        SetupStep {
            key: "hours",
            state: step_state(b.step_hours),
        },
        SetupStep {
            key: "leave",
            state: step_state(b.step_leave),
        },
        SetupStep {
            key: "employees",
            state: step_state(b.step_employees),
        },
    ];
    let done = steps.iter().filter(|s| s.state == "done").count();
    Ok(SetupInfo {
        done,
        total: steps.len(),
        complete: done == steps.len(),
        steps,
    })
}

pub async fn session_info(
    db: &SqlitePool,
    user_id: i64,
    token: Option<String>,
) -> ApiResult<SessionInfo> {
    let user: UserInfo = sqlx::query_as(
        "SELECT u.id, u.name, u.phone, u.email, u.is_admin, u.is_owner, u.locale, u.theme,
                (SELECT e.id FROM employees e WHERE e.user_id = u.id AND e.active = 1) AS employee_id
         FROM users u WHERE u.id = ?",
    )
    .bind(user_id)
    .fetch_one(db)
    .await?;
    let b = business(db).await?;
    let location_count: i64 = sqlx::query_scalar("SELECT count(*) FROM locations WHERE active = 1")
        .fetch_one(db)
        .await?;
    Ok(SessionInfo {
        user,
        business: BusinessInfo {
            logo_url: logo_url(b.logo_path.as_deref()),
            name: b.name,
            timezone: b.timezone,
            locale: b.locale,
            location_count,
            require_selfie: b.require_selfie,
            validate_location: b.validate_location,
        },
        setup: setup_info(db).await?,
        token,
    })
}

/// Start a session: a cookie for the browser, a bearer token for the APK.
pub async fn start_session(
    state: &AppState,
    headers: &HeaderMap,
    user_id: i64,
    client: Option<&str>,
) -> ApiResult<Response> {
    let now = state.clock.now();
    let ua = headers
        .get(header::USER_AGENT)
        .and_then(|v| v.to_str().ok());
    if client == Some("app") {
        let token = create_session(&state.db, user_id, SessionKind::Bearer, now, ua).await?;
        let info = session_info(&state.db, user_id, Some(token)).await?;
        return Ok(Json(info).into_response());
    }
    let token = create_session(&state.db, user_id, SessionKind::Cookie, now, ua).await?;
    let info = session_info(&state.db, user_id, None).await?;
    let mut res = Json(info).into_response();
    res.headers_mut().insert(
        header::SET_COOKIE,
        session_cookie(&token, auth::is_https(headers)),
    );
    Ok(res)
}

// ---- Sign in / out ----------------------------------------------------------

#[derive(Deserialize)]
struct LoginBody {
    login: String,
    password: String,
    client: Option<String>,
}

async fn login(
    State(state): State<AppState>,
    PeerIp(peer): PeerIp,
    headers: HeaderMap,
    JsonBody(body): JsonBody<LoginBody>,
) -> ApiResult<Response> {
    let ip_key = format!("ip:{}", client_ip(&headers, peer));
    let login = parse_login(&body.login)
        .ok_or(ApiError::validation("login", "auth.invalid_credentials"))?;
    let login_key = match &login {
        Login::Email(e) => format!("login:{e}"),
        Login::Phone(p) => format!("login:{p}"),
    };
    if state.limiter.is_blocked(&ip_key) || state.limiter.is_blocked(&login_key) {
        return Err(ApiError::new(
            StatusCode::TOO_MANY_REQUESTS,
            "auth.rate_limited",
        ));
    }
    let row: Option<(i64, Option<String>, i64)> = match &login {
        Login::Email(e) => {
            sqlx::query_as("SELECT id, password_hash, active FROM users WHERE email = ?")
                .bind(e)
                .fetch_optional(&state.db)
                .await?
        }
        Login::Phone(p) => {
            sqlx::query_as("SELECT id, password_hash, active FROM users WHERE phone = ?")
                .bind(p)
                .fetch_optional(&state.db)
                .await?
        }
    };
    let ok = match &row {
        Some((_, Some(hash), _)) => verify_password(body.password.clone(), hash.clone()).await,
        _ => {
            // Same work for unknown accounts, so timing does not reveal them.
            let _ = hash_password(body.password.clone()).await;
            false
        }
    };
    let Some((user_id, _, active)) = row.filter(|_| ok) else {
        state.limiter.record_failure(&ip_key);
        state.limiter.record_failure(&login_key);
        return Err(ApiError::new(
            StatusCode::UNAUTHORIZED,
            "auth.invalid_credentials",
        ));
    };
    if active == 0 {
        return Err(ApiError::new(
            StatusCode::FORBIDDEN,
            "auth.account_inactive",
        ));
    }
    state.limiter.reset(&login_key);
    start_session(&state, &headers, user_id, body.client.as_deref()).await
}

async fn logout(State(state): State<AppState>, user: CurrentUser) -> ApiResult<Response> {
    sqlx::query("DELETE FROM sessions WHERE token_hash = ?")
        .bind(&user.token_hash)
        .execute(&state.db)
        .await?;
    let mut res = ok().into_response();
    res.headers_mut()
        .insert(header::SET_COOKIE, auth::clear_cookie());
    Ok(res)
}

async fn session(State(state): State<AppState>, user: CurrentUser) -> ApiResult<Json<SessionInfo>> {
    Ok(Json(session_info(&state.db, user.id, None).await?))
}

// ---- Preferences ------------------------------------------------------------

#[derive(Deserialize)]
struct AccountPatch {
    locale: Option<String>,
    theme: Option<String>,
}

async fn update_account(
    State(state): State<AppState>,
    user: CurrentUser,
    JsonBody(body): JsonBody<AccountPatch>,
) -> ApiResult<Json<SessionInfo>> {
    if let Some(locale) = body.locale.as_deref() {
        if !matches!(locale, "id" | "en") {
            return Err(ApiError::invalid("locale"));
        }
        sqlx::query("UPDATE users SET locale = ? WHERE id = ?")
            .bind(locale)
            .bind(user.id)
            .execute(&state.db)
            .await?;
    }
    if let Some(theme) = body.theme.as_deref() {
        if !matches!(theme, "light" | "dark" | "system") {
            return Err(ApiError::invalid("theme"));
        }
        sqlx::query("UPDATE users SET theme = ? WHERE id = ?")
            .bind(theme)
            .bind(user.id)
            .execute(&state.db)
            .await?;
    }
    Ok(Json(session_info(&state.db, user.id, None).await?))
}

#[derive(Deserialize)]
struct PasswordBody {
    current: String,
    new: String,
}

async fn change_password(
    State(state): State<AppState>,
    user: CurrentUser,
    JsonBody(body): JsonBody<PasswordBody>,
) -> ApiResult<Json<serde_json::Value>> {
    let hash: Option<String> = sqlx::query_scalar("SELECT password_hash FROM users WHERE id = ?")
        .bind(user.id)
        .fetch_one(&state.db)
        .await?;
    let valid = match hash {
        Some(h) => verify_password(body.current, h).await,
        None => false,
    };
    if !valid {
        return Err(ApiError::validation("current", "auth.wrong_password"));
    }
    check_password_rules(&body.new)?;
    let new_hash = hash_password(body.new).await?;
    sqlx::query("UPDATE users SET password_hash = ? WHERE id = ?")
        .bind(new_hash)
        .bind(user.id)
        .execute(&state.db)
        .await?;
    // Sign out other devices.
    sqlx::query("DELETE FROM sessions WHERE user_id = ? AND token_hash != ?")
        .bind(user.id)
        .bind(&user.token_hash)
        .execute(&state.db)
        .await?;
    Ok(ok())
}

// ---- Invite and reset links -------------------------------------------------

#[derive(Serialize)]
pub struct LinkCreated {
    pub kind: &'static str,
    pub path: String,
    pub expires_at: String,
}

/// Make a new invite (`/i/<token>`) or reset (`/r/<token>`) link. Older unused
/// links of the same kind stop working.
pub async fn make_link(
    conn: &mut sqlx::SqliteConnection,
    now: OffsetDateTime,
    user_id: i64,
    kind: &'static str,
    created_by: i64,
) -> Result<LinkCreated, sqlx::Error> {
    sqlx::query("DELETE FROM account_links WHERE user_id = ? AND kind = ? AND used_at IS NULL")
        .bind(user_id)
        .bind(kind)
        .execute(&mut *conn)
        .await?;
    let token = auth::new_token();
    let expires = now + Duration::days(LINK_DAYS);
    sqlx::query(
        "INSERT INTO account_links (token_hash, user_id, kind, created_by, created_at, expires_at) VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(token_hash(&token))
    .bind(user_id)
    .bind(kind)
    .bind(created_by)
    .bind(fmt_ts(now))
    .bind(fmt_ts(expires))
    .execute(&mut *conn)
    .await?;
    let prefix = if kind == "invite" { "i" } else { "r" };
    Ok(LinkCreated {
        kind,
        path: format!("/{prefix}/{token}"),
        expires_at: fmt_ts(expires),
    })
}

#[derive(Deserialize)]
struct CreateLinkBody {
    kind: String,
}

async fn create_link(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(user_id): Path<i64>,
    JsonBody(body): JsonBody<CreateLinkBody>,
) -> ApiResult<Json<LinkCreated>> {
    let kind: &'static str = match body.kind.as_str() {
        "invite" => "invite",
        "reset" => "reset",
        _ => return Err(ApiError::invalid("kind")),
    };
    let target: Option<(i64, Option<String>, bool)> = sqlx::query_as(
        "SELECT active, password_hash, is_admin OR is_owner FROM users WHERE id = ?",
    )
    .bind(user_id)
    .fetch_optional(&state.db)
    .await?;
    let (active, hash, privileged) = target.ok_or_else(ApiError::not_found)?;
    if active == 0 {
        return Err(ApiError::conflict("employee.inactive"));
    }
    // A link sets a new password, so only the owner may make one for another admin
    // or the owner; otherwise any admin could take over the owner's account.
    if privileged && !admin.is_owner && user_id != admin.id {
        return Err(ApiError::new(
            StatusCode::FORBIDDEN,
            "admin.owner_only_link",
        ));
    }
    // An invite is for accounts without a password; afterwards it is a reset.
    let kind = if kind == "invite" && hash.is_some() {
        "reset"
    } else {
        kind
    };
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    let link = make_link(&mut tx, now, user_id, kind, admin.id).await?;
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        if kind == "invite" {
            "account.invite_link"
        } else {
            "account.reset_link"
        },
        Some(("user", user_id)),
        json!({}),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(link))
}

#[derive(sqlx::FromRow)]
struct LinkRow {
    user_id: i64,
    kind: String,
    expires_at: String,
    used_at: Option<String>,
    name: String,
    phone: Option<String>,
    email: Option<String>,
    active: i64,
}

async fn find_link(state: &AppState, token: &str) -> ApiResult<LinkRow> {
    let row: Option<LinkRow> = sqlx::query_as(
        "SELECT l.user_id, l.kind, l.expires_at, l.used_at, u.name, u.phone, u.email, u.active
         FROM account_links l JOIN users u ON u.id = l.user_id WHERE l.token_hash = ?",
    )
    .bind(token_hash(token))
    .fetch_optional(&state.db)
    .await?;
    let row = row.ok_or(ApiError::new(StatusCode::NOT_FOUND, "link.invalid"))?;
    if row.used_at.is_some() {
        return Err(ApiError::new(StatusCode::GONE, "link.used"));
    }
    if row.active == 0 {
        return Err(ApiError::new(StatusCode::GONE, "link.invalid"));
    }
    if parse_ts(&row.expires_at).is_none_or(|e| e <= state.clock.now()) {
        return Err(ApiError::new(StatusCode::GONE, "link.expired"));
    }
    Ok(row)
}

#[derive(Serialize)]
struct LinkInfo {
    kind: String,
    name: String,
    login: Option<String>,
    business_name: String,
    expires_at: String,
}

async fn link_info(
    State(state): State<AppState>,
    Path(token): Path<String>,
) -> ApiResult<Json<LinkInfo>> {
    let row = find_link(&state, &token).await?;
    let b = business(&state.db).await?;
    Ok(Json(LinkInfo {
        kind: row.kind,
        name: row.name,
        login: row.email.or(row.phone),
        business_name: b.name,
        expires_at: row.expires_at,
    }))
}

#[derive(Deserialize)]
struct UseLinkBody {
    password: String,
    client: Option<String>,
}

async fn use_link(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(token): Path<String>,
    JsonBody(body): JsonBody<UseLinkBody>,
) -> ApiResult<Response> {
    let row = find_link(&state, &token).await?;
    check_password_rules(&body.password)?;
    let hash = hash_password(body.password).await?;
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    let updated = sqlx::query(
        "UPDATE account_links SET used_at = ? WHERE token_hash = ? AND used_at IS NULL",
    )
    .bind(fmt_ts(now))
    .bind(token_hash(&token))
    .execute(&mut *tx)
    .await?;
    if updated.rows_affected() == 0 {
        return Err(ApiError::new(StatusCode::GONE, "link.used"));
    }
    sqlx::query("UPDATE users SET password_hash = ? WHERE id = ?")
        .bind(hash)
        .bind(row.user_id)
        .execute(&mut *tx)
        .await?;
    if row.kind == "reset" {
        sqlx::query("DELETE FROM sessions WHERE user_id = ?")
            .bind(row.user_id)
            .execute(&mut *tx)
            .await?;
    }
    activity::log(
        &mut tx,
        now,
        Some(row.user_id),
        if row.kind == "invite" {
            "account.activated"
        } else {
            "account.password_reset"
        },
        Some(("user", row.user_id)),
        json!({}),
    )
    .await?;
    tx.commit().await?;
    start_session(&state, &headers, row.user_id, body.client.as_deref()).await
}
