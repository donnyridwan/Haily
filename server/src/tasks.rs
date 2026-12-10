//! Background jobs started by `serve`.

use crate::AppState;

/// Start periodic jobs (photo retention, daily backup, session cleanup).
pub fn spawn(state: AppState) {
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(std::time::Duration::from_secs(3600));
        loop {
            tick.tick().await;
            if let Err(e) = hourly(&state).await {
                tracing::warn!(error = %e.code, "background job failed");
            }
        }
    });
}

pub async fn hourly(state: &AppState) -> crate::error::ApiResult<()> {
    let now = crate::timeutil::fmt_ts(state.clock.now());
    sqlx::query("DELETE FROM sessions WHERE expires_at < ?")
        .bind(&now)
        .execute(&state.db)
        .await?;
    if let Some(p) = crate::routes::system::daily_backup(state).await? {
        tracing::info!(path = %p.display(), "daily backup written");
    }
    contract_reminders(state).await?;
    let removed = crate::routes::attendance::purge_photos(state).await?;
    if removed > 0 {
        tracing::info!(removed, "old attendance photos deleted");
    }
    Ok(())
}

/// Tell admins once, 30 days ahead, that a contract is ending.
pub async fn contract_reminders(state: &AppState) -> crate::error::ApiResult<()> {
    let Ok(biz) = crate::routes::business(&state.db).await else {
        return Ok(());
    };
    let today = crate::timeutil::local_date(state.clock.now(), &biz.timezone);
    let until = crate::timeutil::fmt_date(today + time::Duration::days(30));
    let due: Vec<(i64, i64, String, String)> = sqlx::query_as(
        "SELECT d.id, e.id, u.name, d.contract_end FROM documents d JOIN employees e ON e.id = d.employee_id
         JOIN users u ON u.id = e.user_id
         WHERE d.doc_type = 'contract' AND e.active = 1 AND d.contract_end BETWEEN ? AND ?
           AND d.contract_end = (SELECT max(contract_end) FROM documents WHERE employee_id = e.id AND doc_type = 'contract')
           AND NOT EXISTS (SELECT 1 FROM notifications n WHERE n.kind = 'contract_ending' AND json_extract(n.data, '$.document_id') = d.id)",
    )
    .bind(crate::timeutil::fmt_date(today))
    .bind(until)
    .fetch_all(&state.db)
    .await?;
    let mut conn = state.db.acquire().await?;
    for (doc, emp, name, end) in due {
        crate::activity::notify_admins(
            &mut conn,
            state.clock.now(),
            None,
            "contract_ending",
            serde_json::json!({ "document_id": doc, "name": name, "date": end }),
            Some(&format!("/employees/{emp}")),
        )
        .await?;
    }
    Ok(())
}
