//! Company policies: standing rules employees can read any time. Editing the
//! title or body makes a new version; employees confirm they read each version.

use axum::extract::{Multipart, Path, Query, State};
use axum::response::Response;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::AppState;
use crate::activity;
use crate::auth::{AdminUser, CurrentUser};
use crate::error::{ApiError, ApiResult};
use crate::extract::required_text;
use crate::files;
use crate::routes::ok;
use crate::timeutil::fmt_ts;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/policies", get(list).post(create))
        .route("/policies/{id}", get(read_one).post(update).delete(remove))
        .route("/policies/{id}/attachment", get(attachment))
        .route("/policies/{id}/ack", post(ack))
        .route("/policies/{id}/acks", get(acks))
}

#[derive(Serialize, sqlx::FromRow)]
struct Policy {
    id: i64,
    title: String,
    body: String,
    location_id: Option<i64>,
    location_name: Option<String>,
    attachment_name: Option<String>,
    version: i64,
    updated_at: String,
    /// The current user confirmed the current version.
    acked_me: bool,
    /// Employees in scope who confirmed the current version.
    acked_count: i64,
    audience: i64,
}

/// Visible to a user: everyone's or their location's; admins see all.
const SELECT: &str = "SELECT p.id, p.title, p.body, p.location_id, l.name AS location_name, p.attachment_name,
    p.version, p.updated_at,
    EXISTS (SELECT 1 FROM policy_acks k WHERE k.policy_id = p.id AND k.user_id = ?1 AND k.version = p.version) AS acked_me,
    (SELECT count(*) FROM policy_acks k JOIN employees e ON e.user_id = k.user_id AND e.active = 1
        AND (p.location_id IS NULL OR e.location_id = p.location_id) WHERE k.policy_id = p.id AND k.version = p.version) AS acked_count,
    (SELECT count(*) FROM employees e WHERE e.active = 1 AND (p.location_id IS NULL OR e.location_id = p.location_id)) AS audience
    FROM policies p LEFT JOIN locations l ON l.id = p.location_id
    WHERE (?2 OR p.location_id IS NULL OR p.location_id = (SELECT location_id FROM employees WHERE user_id = ?1 AND active = 1))";

/// Admins get counts (`acked` = number); employees get their own state (`acked` = bool).
fn shape(p: Policy, admin: bool) -> Value {
    let mut v = serde_json::to_value(&p).unwrap_or(Value::Null);
    if let Some(o) = v.as_object_mut() {
        let acked = if admin {
            json!(p.acked_count)
        } else {
            json!(p.acked_me)
        };
        o.insert("acked".into(), acked);
        o.remove("acked_me");
        o.remove("acked_count");
        if !admin {
            o.remove("audience");
        }
    }
    v
}

/// `?mine=1`: an admin who is also an employee reads as that employee (`/me` screens).
#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Mine {
    mine: Option<String>,
}

impl Mine {
    pub fn admin(&self, user: &CurrentUser) -> bool {
        user.is_admin && self.mine.as_deref() != Some("1")
    }
}

async fn list(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(q): Query<Mine>,
) -> ApiResult<Json<Vec<Value>>> {
    let admin = q.admin(&user);
    let rows: Vec<Policy> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT} ORDER BY p.updated_at DESC, p.id DESC"
    )))
    .bind(user.id)
    .bind(admin)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(rows.into_iter().map(|p| shape(p, admin)).collect()))
}

async fn find(state: &AppState, user: &CurrentUser, admin: bool, id: i64) -> ApiResult<Policy> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!("{SELECT} AND p.id = ?3")))
        .bind(user.id)
        .bind(admin)
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(ApiError::not_found)
}

async fn read_one(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<i64>,
    Query(q): Query<Mine>,
) -> ApiResult<Json<Value>> {
    let admin = q.admin(&user);
    Ok(Json(shape(find(&state, &user, admin, id).await?, admin)))
}

struct Fields {
    title: String,
    body: String,
    location_id: Option<i64>,
}

async fn fields(state: &AppState, form: &files::Form) -> ApiResult<Fields> {
    let title = required_text(form.text("title").unwrap_or_default(), "title", 120)?;
    let body = required_text(form.text("body").unwrap_or_default(), "body", 20000)?;
    let location_id = match form
        .text("location_id")
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "all")
    {
        Some(v) => {
            let id: i64 = v.parse().map_err(|_| ApiError::invalid("location_id"))?;
            let found: Option<i64> =
                sqlx::query_scalar("SELECT id FROM locations WHERE id = ? AND active = 1")
                    .bind(id)
                    .fetch_optional(&state.db)
                    .await?;
            Some(found.ok_or(ApiError::invalid("location_id"))?)
        }
        None => None,
    };
    Ok(Fields {
        title,
        body,
        location_id,
    })
}

async fn notify_scope(
    tx: &mut sqlx::SqliteConnection,
    now: time::OffsetDateTime,
    id: i64,
    location_id: Option<i64>,
    author: i64,
    kind: &str,
    title: &str,
) -> ApiResult<()> {
    let users: Vec<i64> = sqlx::query_scalar(
        "SELECT user_id FROM employees WHERE active = 1 AND (?1 IS NULL OR location_id = ?1) AND user_id != ?2",
    )
    .bind(location_id)
    .bind(author)
    .fetch_all(&mut *tx)
    .await?;
    for u in users {
        activity::notify(
            &mut *tx,
            now,
            u,
            kind,
            json!({ "title": title }),
            Some(&format!("/me/policies/{id}")),
        )
        .await?;
    }
    Ok(())
}

async fn create(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    mp: Multipart,
) -> ApiResult<Json<Value>> {
    let form = files::read_form(mp, files::MAX_DOCUMENT).await?;
    let f = fields(&state, &form).await?;
    let (path, name) = match form.file {
        Some(file) => (
            Some(files::store(&state.files_dir(), "policies", file.kind.ext(), &file.bytes).await?),
            Some(file.name),
        ),
        None => (None, None),
    };
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO policies (title, body, location_id, attachment_path, attachment_name, author_id, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?) RETURNING id",
    )
    .bind(&f.title)
    .bind(&f.body)
    .bind(f.location_id)
    .bind(path)
    .bind(name)
    .bind(admin.id)
    .bind(fmt_ts(now))
    .bind(fmt_ts(now))
    .fetch_one(&mut *tx)
    .await?;
    notify_scope(
        &mut tx,
        now,
        id,
        f.location_id,
        admin.id,
        "policy_new",
        &f.title,
    )
    .await?;
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "policy.created",
        Some(("policy", id)),
        json!({ "title": f.title }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "id": id })))
}

/// Multipart like create; a new file replaces the old one, `remove_attachment=1` drops it.
async fn update(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<i64>,
    mp: Multipart,
) -> ApiResult<Json<Value>> {
    let form = files::read_form(mp, files::MAX_DOCUMENT).await?;
    let f = fields(&state, &form).await?;
    let old: Option<(String, String, Option<String>)> =
        sqlx::query_as("SELECT title, body, attachment_path FROM policies WHERE id = ?")
            .bind(id)
            .fetch_optional(&state.db)
            .await?;
    let (old_title, old_body, old_path) = old.ok_or_else(ApiError::not_found)?;
    let drop_file = form.file.is_some() || form.text("remove_attachment") == Some("1");
    // A new or removed attachment is new content too: everyone confirms again.
    let changed = old_title != f.title
        || old_body != f.body
        || form.file.is_some()
        || (drop_file && old_path.is_some());
    let new_file = match form.file {
        Some(file) => Some((
            files::store(&state.files_dir(), "policies", file.kind.ext(), &file.bytes).await?,
            file.name,
        )),
        None => None,
    };
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    sqlx::query(
        "UPDATE policies SET title = ?, body = ?, location_id = ?, version = version + ?, updated_at = ? WHERE id = ?",
    )
    .bind(&f.title)
    .bind(&f.body)
    .bind(f.location_id)
    .bind(i64::from(changed))
    .bind(fmt_ts(now))
    .bind(id)
    .execute(&mut *tx)
    .await?;
    if drop_file {
        sqlx::query("UPDATE policies SET attachment_path = ?, attachment_name = ? WHERE id = ?")
            .bind(new_file.as_ref().map(|(p, _)| p.clone()))
            .bind(new_file.as_ref().map(|(_, n)| n.clone()))
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    if changed {
        notify_scope(
            &mut tx,
            now,
            id,
            f.location_id,
            admin.id,
            "policy_updated",
            &f.title,
        )
        .await?;
    }
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "policy.updated",
        Some(("policy", id)),
        json!({ "title": f.title, "new_version": changed }),
    )
    .await?;
    tx.commit().await?;
    if drop_file {
        files::remove(&state.files_dir(), old_path.as_deref()).await;
    }
    Ok(ok())
}

async fn remove(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    let row: Option<(String, Option<String>)> =
        sqlx::query_as("DELETE FROM policies WHERE id = ? RETURNING title, attachment_path")
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?;
    let (title, path) = row.ok_or_else(ApiError::not_found)?;
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "policy.deleted",
        Some(("policy", id)),
        json!({ "title": title }),
    )
    .await?;
    tx.commit().await?;
    files::remove(&state.files_dir(), path.as_deref()).await;
    Ok(ok())
}

async fn attachment(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<i64>,
) -> ApiResult<Response> {
    find(&state, &user, user.is_admin, id).await?;
    let (path, name): (Option<String>, Option<String>) =
        sqlx::query_as("SELECT attachment_path, attachment_name FROM policies WHERE id = ?")
            .bind(id)
            .fetch_one(&state.db)
            .await?;
    files::serve(
        &state.files_dir(),
        &path.ok_or_else(ApiError::not_found)?,
        name.as_deref(),
    )
    .await
}

async fn ack(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let p = find(&state, &user, user.is_admin, id).await?;
    sqlx::query(
        "INSERT INTO policy_acks (policy_id, user_id, version, acked_at) VALUES (?, ?, ?, ?)
         ON CONFLICT (policy_id, user_id) DO UPDATE SET version = excluded.version, acked_at = excluded.acked_at",
    )
    .bind(id)
    .bind(user.id)
    .bind(p.version)
    .bind(fmt_ts(state.clock.now()))
    .execute(&state.db)
    .await?;
    Ok(ok())
}

/// Who confirmed the current version, and who has not yet.
async fn acks(
    State(state): State<AppState>,
    AdminUser(_): AdminUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let rows: Vec<(String, Option<String>)> = sqlx::query_as(
        "SELECT u.name, k.acked_at FROM policies p
         JOIN employees e ON e.active = 1 AND (p.location_id IS NULL OR e.location_id = p.location_id)
         JOIN users u ON u.id = e.user_id
         LEFT JOIN policy_acks k ON k.policy_id = p.id AND k.user_id = e.user_id AND k.version = p.version
         WHERE p.id = ? ORDER BY k.acked_at IS NULL, k.acked_at DESC, u.name",
    )
    .bind(id)
    .fetch_all(&state.db)
    .await?;
    let (done, pending): (Vec<_>, Vec<_>) = rows.into_iter().partition(|(_, at)| at.is_some());
    Ok(Json(json!({
        "acked": done.into_iter().map(|(name, at)| json!({ "name": name, "at": at })).collect::<Vec<_>>(),
        "pending": pending.into_iter().map(|(name, _)| json!({ "name": name })).collect::<Vec<_>>(),
    })))
}
