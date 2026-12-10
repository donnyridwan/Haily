//! First-run setup. Steps 1-2 (business + first admin) are one request that
//! also signs the owner in; steps 3-6 use the normal settings/employee
//! endpoints, and can be skipped (they then show as tasks on Home).

use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::response::Response;
use axum::routing::post;
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;

use crate::AppState;
use crate::activity;
use crate::auth::{AdminUser, Login, check_password_rules, hash_password, parse_login};
use crate::error::{ApiError, ApiResult};
use crate::extract::{JsonBody, required_text};
use crate::routes::account::{SetupInfo, setup_info, start_session};
use crate::timeutil::{TIMEZONES, fmt_ts};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/setup", post(start))
        .route("/setup/steps/{key}/{action}", post(mark_step))
}

#[derive(Deserialize)]
struct SetupBody {
    business_name: String,
    timezone: Option<String>,
    locale: Option<String>,
    admin_name: String,
    login: String,
    password: String,
    client: Option<String>,
}

async fn start(
    State(state): State<AppState>,
    headers: HeaderMap,
    JsonBody(body): JsonBody<SetupBody>,
) -> ApiResult<Response> {
    let business_name = required_text(&body.business_name, "business_name", 100)?;
    let admin_name = required_text(&body.admin_name, "admin_name", 100)?;
    let timezone = body.timezone.unwrap_or_else(|| "Asia/Jakarta".into());
    if !TIMEZONES.contains(&timezone.as_str()) {
        return Err(ApiError::invalid("timezone"));
    }
    let locale = body.locale.unwrap_or_else(|| "id".into());
    if !matches!(locale.as_str(), "id" | "en") {
        return Err(ApiError::invalid("locale"));
    }
    let login = parse_login(&body.login).ok_or(ApiError::invalid("login"))?;
    check_password_rules(&body.password)?;
    let hash = hash_password(body.password).await?;
    let now = state.clock.now();

    let mut tx = state.db.begin().await?;
    let users: i64 = sqlx::query_scalar("SELECT count(*) FROM users")
        .fetch_one(&mut *tx)
        .await?;
    if users > 0 {
        return Err(ApiError::conflict("setup.already_done"));
    }
    sqlx::query(
        "INSERT INTO business (id, name, timezone, locale, created_at) VALUES (1, ?, ?, ?, ?)
         ON CONFLICT(id) DO UPDATE SET name = excluded.name, timezone = excluded.timezone, locale = excluded.locale",
    )
    .bind(&business_name)
    .bind(&timezone)
    .bind(&locale)
    .bind(fmt_ts(now))
    .execute(&mut *tx)
    .await?;
    let (phone, email) = match login {
        Login::Phone(p) => (Some(p), None),
        Login::Email(e) => (None, Some(e)),
    };
    let user_id: i64 = sqlx::query_scalar(
        "INSERT INTO users (name, phone, email, password_hash, is_admin, is_owner, locale, created_at)
         VALUES (?, ?, ?, ?, 1, 1, ?, ?) RETURNING id",
    )
    .bind(&admin_name)
    .bind(phone)
    .bind(email)
    .bind(hash)
    .bind(&locale)
    .bind(fmt_ts(now))
    .fetch_one(&mut *tx)
    .await?;
    activity::log(
        &mut tx,
        now,
        Some(user_id),
        "setup.started",
        None,
        json!({ "business": business_name }),
    )
    .await?;
    tx.commit().await?;
    start_session(&state, &headers, user_id, body.client.as_deref()).await
}

pub fn step_column(key: &str) -> Option<&'static str> {
    match key {
        "location" => Some("step_location"),
        "hours" => Some("step_hours"),
        "leave" => Some("step_leave"),
        "employees" => Some("step_employees"),
        _ => None,
    }
}

/// Mark a setup step done (value 1). Used by the endpoints that complete a step.
pub async fn complete_step(
    conn: &mut sqlx::SqliteConnection,
    key: &str,
) -> Result<(), sqlx::Error> {
    if let Some(col) = step_column(key) {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "UPDATE business SET {col} = 1 WHERE id = 1"
        )))
        .execute(conn)
        .await?;
    }
    Ok(())
}

async fn mark_step(
    State(state): State<AppState>,
    AdminUser(_): AdminUser,
    Path((key, action)): Path<(String, String)>,
) -> ApiResult<Json<SetupInfo>> {
    let col = step_column(&key).ok_or_else(ApiError::not_found)?;
    let sql = match action.as_str() {
        // Skipping never undoes a step that is already done.
        "skip" => format!("UPDATE business SET {col} = 2 WHERE id = 1 AND {col} = 0"),
        "done" => format!("UPDATE business SET {col} = 1 WHERE id = 1"),
        _ => return Err(ApiError::not_found()),
    };
    sqlx::query(sqlx::AssertSqlSafe(sql))
        .execute(&state.db)
        .await?;
    Ok(Json(setup_info(&state.db).await?))
}
