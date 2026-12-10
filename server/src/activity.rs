//! Activity log (append-only) and in-app notifications.

use serde_json::Value;
use sqlx::SqliteConnection;
use time::OffsetDateTime;

use crate::timeutil::fmt_ts;

/// Record an important action. The table rejects updates and deletes.
pub async fn log(
    conn: &mut SqliteConnection,
    now: OffsetDateTime,
    actor: Option<i64>,
    action: &str,
    target: Option<(&str, i64)>,
    details: Value,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO activity_log (at, actor_id, action, target_type, target_id, details) VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(fmt_ts(now))
    .bind(actor)
    .bind(action)
    .bind(target.map(|t| t.0))
    .bind(target.map(|t| t.1))
    .bind(details.to_string())
    .execute(conn)
    .await?;
    Ok(())
}

/// Add an in-app notification for one user. `kind` is an i18n key suffix.
pub async fn notify(
    conn: &mut SqliteConnection,
    now: OffsetDateTime,
    user_id: i64,
    kind: &str,
    data: Value,
    link: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO notifications (user_id, kind, data, link, created_at) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(user_id)
    .bind(kind)
    .bind(data.to_string())
    .bind(link)
    .bind(fmt_ts(now))
    .execute(conn)
    .await?;
    Ok(())
}

/// Notify every active admin, except `except` (usually the actor).
pub async fn notify_admins(
    conn: &mut SqliteConnection,
    now: OffsetDateTime,
    except: Option<i64>,
    kind: &str,
    data: Value,
    link: Option<&str>,
) -> Result<(), sqlx::Error> {
    let admins: Vec<i64> =
        sqlx::query_scalar("SELECT id FROM users WHERE is_admin = 1 AND active = 1")
            .fetch_all(&mut *conn)
            .await?;
    for id in admins.into_iter().filter(|id| Some(*id) != except) {
        notify(conn, now, id, kind, data.clone(), link).await?;
    }
    Ok(())
}
