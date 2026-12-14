//! Background jobs started by `serve`.

use crate::AppState;

/// Start periodic jobs (photo retention, daily backup, session cleanup).
pub fn spawn(state: AppState) {
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(std::time::Duration::from_secs(3600));
        loop {
            tick.tick().await;
            hourly(&state).await;
        }
    });
}

/// Each job runs even when an earlier one fails (a failed backup on a full disk
/// must not stop old photos from being deleted).
pub async fn hourly(state: &AppState) {
    let now = crate::timeutil::fmt_ts(state.clock.now());
    let sessions = sqlx::query("DELETE FROM sessions WHERE expires_at < ?")
        .bind(&now)
        .execute(&state.db)
        .await;
    report("session cleanup", sessions.map_err(Into::into));
    match crate::routes::system::daily_backup(state).await {
        Ok(Some(p)) => tracing::info!(path = %p.display(), "daily backup written"),
        r => report("daily backup", r.map(|_| ())),
    }
    report("contract reminders", contract_reminders(state).await);
    report("probation reminders", probation_reminders(state).await);
    report("finished exits", finish_exits(state).await);
    match crate::routes::attendance::purge_photos(state).await {
        Ok(removed) if removed > 0 => tracing::info!(removed, "old attendance photos deleted"),
        r => report("photo retention", r.map(|_| ())),
    }
}

fn report<T>(job: &str, r: crate::error::ApiResult<T>) {
    if let Err(e) = r {
        tracing::warn!(job, error = %e.code, "background job failed");
    }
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

/// Tell admins once, 14 days ahead, that an employee's probation ends.
pub async fn probation_reminders(state: &AppState) -> crate::error::ApiResult<()> {
    let Ok(biz) = crate::routes::business(&state.db).await else {
        return Ok(());
    };
    let today = crate::timeutil::local_date(state.clock.now(), &biz.timezone);
    let until = crate::timeutil::fmt_date(today + time::Duration::days(14));
    let due: Vec<(i64, String, String)> = sqlx::query_as(
        "SELECT e.id, u.name, e.probation_end FROM employees e JOIN users u ON u.id = e.user_id
         WHERE e.active = 1 AND e.probation_end BETWEEN ? AND ?
           AND NOT EXISTS (SELECT 1 FROM notifications n WHERE n.kind = 'probation_ending'
                           AND json_extract(n.data, '$.employee_id') = e.id
                           AND json_extract(n.data, '$.date') = e.probation_end)",
    )
    .bind(crate::timeutil::fmt_date(today))
    .bind(until)
    .fetch_all(&state.db)
    .await?;
    let mut conn = state.db.acquire().await?;
    for (emp, name, end) in due {
        crate::activity::notify_admins(
            &mut conn,
            state.clock.now(),
            None,
            "probation_ending",
            serde_json::json!({ "employee_id": emp, "name": name, "date": end }),
            Some(&format!("/employees/{emp}")),
        )
        .await?;
    }
    Ok(())
}

/// Close the accounts of employees whose last day has passed (offboarding).
pub async fn finish_exits(state: &AppState) -> crate::error::ApiResult<()> {
    let Ok(biz) = crate::routes::business(&state.db).await else {
        return Ok(());
    };
    let now = state.clock.now();
    let today = crate::timeutil::fmt_date(crate::timeutil::local_date(now, &biz.timezone));
    let due: Vec<(i64, i64, bool, String, Option<String>)> = sqlx::query_as(
        "SELECT e.id, e.user_id, u.is_owner, e.exit_date, e.exit_reason FROM employees e JOIN users u ON u.id = e.user_id
         WHERE e.active = 1 AND e.exit_date < ?",
    )
    .bind(&today)
    .fetch_all(&state.db)
    .await?;
    for (id, user_id, is_owner, last_day, reason) in due {
        let mut tx = state.db.begin().await?;
        crate::routes::employees::deactivate_now(
            &mut tx,
            id,
            user_id,
            is_owner,
            &last_day,
            reason.as_deref(),
            now,
        )
        .await?;
        crate::activity::log(
            &mut tx,
            now,
            None,
            "employee.deactivated",
            Some(("employee", id)),
            serde_json::json!({ "reason": reason, "date": last_day, "offboarding": true }),
        )
        .await?;
        tx.commit().await?;
    }
    Ok(())
}
