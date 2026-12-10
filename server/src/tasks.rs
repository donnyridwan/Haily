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
    let removed = crate::routes::attendance::purge_photos(state).await?;
    if removed > 0 {
        tracing::info!(removed, "old attendance photos deleted");
    }
    Ok(())
}
