//! Announcements, in-app notifications and the activity log viewer.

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
use crate::extract::{JsonBody, required_text};
use crate::files;
use crate::routes::{business, ok};
use crate::timeutil::{at_local, fmt_ts, parse_date};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/announcements", get(list).post(create))
        .route("/announcements/{id}", get(read_one).delete(remove))
        .route("/announcements/{id}/attachment", get(attachment))
        .route("/announcements/{id}/reads", get(reads))
        .route("/notifications", get(notifications))
        .route("/notifications/read", post(mark_read))
        .route("/activity", get(activity_log))
}

// ---- Announcements ----------------------------------------------------------

#[derive(Serialize, sqlx::FromRow)]
struct Announcement {
    id: i64,
    title: String,
    body: String,
    location_id: Option<i64>,
    location_name: Option<String>,
    attachment_name: Option<String>,
    author_name: Option<String>,
    created_at: String,
    read: bool,
    read_count: i64,
    audience: i64,
}

/// Visible to a user: everyone's, or their location's. Admins see all.
/// `read_count` counts only the audience (the author's own read is not counted).
const SELECT: &str = "SELECT a.id, a.title, a.body, a.location_id, l.name AS location_name, a.attachment_name,
    u.name AS author_name, a.created_at,
    EXISTS (SELECT 1 FROM announcement_reads r WHERE r.announcement_id = a.id AND r.user_id = ?1) AS read,
    (SELECT count(*) FROM announcement_reads r JOIN employees e ON e.user_id = r.user_id AND e.active = 1
        AND (a.location_id IS NULL OR e.location_id = a.location_id) WHERE r.announcement_id = a.id) AS read_count,
    (SELECT count(*) FROM employees e WHERE e.active = 1 AND (a.location_id IS NULL OR e.location_id = a.location_id)) AS audience
    FROM announcements a LEFT JOIN locations l ON l.id = a.location_id LEFT JOIN users u ON u.id = a.author_id
    WHERE (?2 OR a.location_id IS NULL OR a.location_id = (SELECT location_id FROM employees WHERE user_id = ?1 AND active = 1))";

async fn list(State(state): State<AppState>, user: CurrentUser) -> ApiResult<Json<Value>> {
    let rows: Vec<Announcement> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT} ORDER BY a.created_at DESC, a.id DESC LIMIT 200"
    )))
    .bind(user.id)
    .bind(user.is_admin)
    .fetch_all(&state.db)
    .await?;
    let unread = rows.iter().filter(|a| !a.read).count();
    Ok(Json(json!({ "rows": rows, "unread": unread })))
}

async fn find(state: &AppState, user: &CurrentUser, id: i64) -> ApiResult<Announcement> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!("{SELECT} AND a.id = ?3")))
        .bind(user.id)
        .bind(user.is_admin)
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(ApiError::not_found)
}

async fn read_one(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<Announcement>> {
    let mut a = find(&state, &user, id).await?;
    if !a.read {
        sqlx::query("INSERT OR IGNORE INTO announcement_reads (announcement_id, user_id, read_at) VALUES (?, ?, ?)")
            .bind(id)
            .bind(user.id)
            .bind(fmt_ts(state.clock.now()))
            .execute(&state.db)
            .await?;
        a.read = true;
    }
    Ok(Json(a))
}

async fn create(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    mp: Multipart,
) -> ApiResult<Json<Value>> {
    let form = files::read_form(mp, files::MAX_DOCUMENT).await?;
    let title = required_text(form.text("title").unwrap_or_default(), "title", 120)?;
    let body = required_text(form.text("body").unwrap_or_default(), "body", 5000)?;
    let location_id: Option<i64> = match form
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
    let (path, name) = match form.file {
        Some(f) => (
            Some(files::store(&state.files_dir(), "announcements", f.kind.ext(), &f.bytes).await?),
            Some(f.name),
        ),
        None => (None, None),
    };
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO announcements (title, body, location_id, attachment_path, attachment_name, author_id, created_at)
         VALUES (?, ?, ?, ?, ?, ?, ?) RETURNING id",
    )
    .bind(&title)
    .bind(&body)
    .bind(location_id)
    .bind(path)
    .bind(name)
    .bind(admin.id)
    .bind(fmt_ts(now))
    .fetch_one(&mut *tx)
    .await?;
    // The author has read it.
    sqlx::query(
        "INSERT INTO announcement_reads (announcement_id, user_id, read_at) VALUES (?, ?, ?)",
    )
    .bind(id)
    .bind(admin.id)
    .bind(fmt_ts(now))
    .execute(&mut *tx)
    .await?;
    let users: Vec<i64> = sqlx::query_scalar(
        "SELECT user_id FROM employees WHERE active = 1 AND (?1 IS NULL OR location_id = ?1) AND user_id != ?2",
    )
    .bind(location_id)
    .bind(admin.id)
    .fetch_all(&mut *tx)
    .await?;
    for u in users {
        activity::notify(
            &mut tx,
            now,
            u,
            "announcement",
            json!({ "title": title }),
            Some(&format!("/me/info/{id}")),
        )
        .await?;
    }
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "announcement.created",
        Some(("announcement", id)),
        json!({ "title": title }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "id": id })))
}

async fn remove(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let row: Option<(String, Option<String>)> =
        sqlx::query_as("SELECT title, attachment_path FROM announcements WHERE id = ?")
            .bind(id)
            .fetch_optional(&state.db)
            .await?;
    let (title, path) = row.ok_or_else(ApiError::not_found)?;
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    sqlx::query("DELETE FROM announcements WHERE id = ?")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "announcement.deleted",
        Some(("announcement", id)),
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
    find(&state, &user, id).await?;
    let (path, name): (Option<String>, Option<String>) =
        sqlx::query_as("SELECT attachment_path, attachment_name FROM announcements WHERE id = ?")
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

async fn reads(
    State(state): State<AppState>,
    AdminUser(_): AdminUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let rows: Vec<(i64, String, Option<String>)> = sqlx::query_as(
        "SELECT e.id, u.name, r.read_at FROM announcements a
         JOIN employees e ON e.active = 1 AND (a.location_id IS NULL OR e.location_id = a.location_id)
         JOIN users u ON u.id = e.user_id
         LEFT JOIN announcement_reads r ON r.announcement_id = a.id AND r.user_id = e.user_id
         WHERE a.id = ? ORDER BY r.read_at IS NULL, u.name COLLATE NOCASE",
    )
    .bind(id)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(json!(
        rows.into_iter()
            .map(|(e, n, r)| json!({ "employee_id": e, "name": n, "read_at": r }))
            .collect::<Vec<_>>()
    )))
}

// ---- Notifications ----------------------------------------------------------

#[derive(Serialize, sqlx::FromRow)]
struct Notification {
    id: i64,
    kind: String,
    data: sqlx::types::Json<Value>,
    link: Option<String>,
    created_at: String,
    read_at: Option<String>,
}

async fn notifications(State(state): State<AppState>, user: CurrentUser) -> ApiResult<Json<Value>> {
    let rows: Vec<Notification> = sqlx::query_as(
        "SELECT id, kind, data, link, created_at, read_at FROM notifications WHERE user_id = ? ORDER BY id DESC LIMIT 50",
    )
    .bind(user.id)
    .fetch_all(&state.db)
    .await?;
    let unread: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM notifications WHERE user_id = ? AND read_at IS NULL",
    )
    .bind(user.id)
    .fetch_one(&state.db)
    .await?;
    Ok(Json(json!({ "rows": rows, "unread": unread })))
}

#[derive(Deserialize)]
struct ReadBody {
    /// Omit to mark everything read.
    ids: Option<Vec<i64>>,
}

async fn mark_read(
    State(state): State<AppState>,
    user: CurrentUser,
    JsonBody(b): JsonBody<ReadBody>,
) -> ApiResult<Json<Value>> {
    let now = fmt_ts(state.clock.now());
    match b.ids {
        None => {
            sqlx::query(
                "UPDATE notifications SET read_at = ? WHERE user_id = ? AND read_at IS NULL",
            )
            .bind(&now)
            .bind(user.id)
            .execute(&state.db)
            .await?;
        }
        Some(ids) => {
            for id in ids.into_iter().take(100) {
                sqlx::query("UPDATE notifications SET read_at = ? WHERE user_id = ? AND id = ? AND read_at IS NULL")
                    .bind(&now)
                    .bind(user.id)
                    .bind(id)
                    .execute(&state.db)
                    .await?;
            }
        }
    }
    Ok(ok())
}

// ---- Activity log -----------------------------------------------------------

#[derive(Deserialize)]
struct LogQuery {
    before_id: Option<i64>,
    actor_id: Option<i64>,
    /// Prefix such as `payroll` or `attendance.corrected`.
    action: Option<String>,
    /// Business-local day (`YYYY-MM-DD`): only entries from that day.
    date: Option<String>,
    limit: Option<i64>,
}

#[derive(Serialize, sqlx::FromRow)]
struct LogRow {
    id: i64,
    at: String,
    actor_id: Option<i64>,
    actor_name: Option<String>,
    action: String,
    target_type: Option<String>,
    target_id: Option<i64>,
    target_name: Option<String>,
    details: sqlx::types::Json<Value>,
}

async fn activity_log(
    State(state): State<AppState>,
    AdminUser(_): AdminUser,
    Query(q): Query<LogQuery>,
) -> ApiResult<Json<Vec<LogRow>>> {
    // The day runs from local midnight to local midnight; `at` is stored in UTC.
    let (from, to) = match q.date.as_deref().filter(|d| !d.is_empty()) {
        Some(d) => {
            let day = parse_date(d).ok_or(ApiError::invalid("date"))?;
            let tz = business(&state.db).await?.timezone;
            let start = at_local(day, 0, &tz);
            (
                Some(fmt_ts(start)),
                Some(fmt_ts(start + time::Duration::days(1))),
            )
        }
        None => (None, None),
    };
    Ok(Json(
        sqlx::query_as(
            "SELECT a.id, a.at, a.actor_id, u.name AS actor_name, a.action, a.target_type, a.target_id,
                CASE a.target_type
                    WHEN 'employee' THEN (SELECT tu.name FROM employees te JOIN users tu ON tu.id = te.user_id WHERE te.id = a.target_id)
                    WHEN 'user' THEN (SELECT name FROM users WHERE id = a.target_id)
                    WHEN 'location' THEN (SELECT name FROM locations WHERE id = a.target_id)
                END AS target_name,
                a.details
             FROM activity_log a LEFT JOIN users u ON u.id = a.actor_id
             WHERE (?1 IS NULL OR a.id < ?1) AND (?2 IS NULL OR a.actor_id = ?2) AND (?3 IS NULL OR a.action LIKE ?3 || '%')
               AND (?5 IS NULL OR a.at >= ?5) AND (?6 IS NULL OR a.at < ?6)
             ORDER BY a.id DESC LIMIT ?4",
        )
        .bind(q.before_id)
        .bind(q.actor_id)
        .bind(q.action.as_deref())
        .bind(q.limit.unwrap_or(50).clamp(1, 200))
        .bind(from)
        .bind(to)
        .fetch_all(&state.db)
        .await?,
    ))
}
