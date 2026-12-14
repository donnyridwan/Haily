//! v1.1: probation reminder, asset records, offboarding.

mod common;

use axum::http::StatusCode;
use common::TestApp;
use serde_json::json;

#[tokio::test]
async fn probation_ending_lists_within_14_days() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    // Today is Mon 7 Dec 2026.
    let (soon, _) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let (later, _) = app.add_employee(&admin, loc, "Joko", "081377778888").await;
    let r = app
        .patch(
            &admin,
            &format!("/employees/{soon}"),
            json!({ "probation_end": "2026-12-13" }),
        )
        .await;
    assert_eq!(
        r.status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&r.body)
    );
    app.patch(
        &admin,
        &format!("/employees/{later}"),
        json!({ "probation_end": "2026-12-27" }),
    )
    .await;

    let list = app
        .get(&admin, "/employees/probation-ending?days=14")
        .await
        .json();
    let ids: Vec<i64> = list
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["employee_id"].as_i64().unwrap())
        .collect();
    assert_eq!(ids, vec![soon]);
    assert_eq!(list[0]["probation_end"], "2026-12-13");
    let e = app.get(&admin, &format!("/employees/{soon}")).await.json();
    assert_eq!(e["probation_end"], "2026-12-13");

    // Clearing it removes the reminder.
    app.patch(
        &admin,
        &format!("/employees/{soon}"),
        json!({ "probation_end": null }),
    )
    .await;
    let list = app
        .get(&admin, "/employees/probation-ending?days=14")
        .await
        .json();
    assert_eq!(list.as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn probation_before_join_rejected() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (id, _) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let e = app.get(&admin, &format!("/employees/{id}")).await.json();
    assert_eq!(e["join_date"], "2026-01-05");
    let r = app
        .patch(
            &admin,
            &format!("/employees/{id}"),
            json!({ "probation_end": "2025-12-31" }),
        )
        .await;
    assert_eq!(r.code(), "employee.probation_before_join");
}

#[tokio::test]
async fn probation_reminder_notifies_admins_once() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (id, _) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    app.patch(
        &admin,
        &format!("/employees/{id}"),
        json!({ "probation_end": "2026-12-15" }),
    )
    .await;
    haily::tasks::probation_reminders(&app.state).await.unwrap();
    haily::tasks::probation_reminders(&app.state).await.unwrap();
    let n: i64 =
        sqlx::query_scalar("SELECT count(*) FROM notifications WHERE kind = 'probation_ending'")
            .fetch_one(&app.state.db)
            .await
            .unwrap();
    assert_eq!(n, 1);
}
