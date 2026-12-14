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

#[tokio::test]
async fn assets_crud_and_me_list() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (id, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let r = app
        .post(
            &admin,
            &format!("/employees/{id}/assets"),
            json!({ "name": "Seragam kasir · 2 stel", "note": "Ukuran M", "handed_on": "2026-01-12" }),
        )
        .await;
    assert_eq!(
        r.status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&r.body)
    );
    let asset = r.json()["id"].as_i64().unwrap();
    app.post(
        &admin,
        &format!("/employees/{id}/assets"),
        json!({ "name": "Kunci loker 14", "handed_on": "2026-01-12" }),
    )
    .await;
    assert_eq!(
        app.post(
            &admin,
            &format!("/employees/{id}/assets"),
            json!({ "name": " ", "handed_on": "2026-01-12" })
        )
        .await
        .code(),
        "validation.required"
    );

    let r = app
        .patch(
            &admin,
            &format!("/assets/{asset}"),
            json!({ "returned_on": "2026-12-01" }),
        )
        .await;
    assert_eq!(r.status, StatusCode::OK);
    let mine = app.get(&sari, "/me/assets").await.json();
    assert_eq!(mine.as_array().unwrap().len(), 2);
    // Held items first, returned ones after.
    assert_eq!(mine[0]["name"], "Kunci loker 14");
    assert_eq!(mine[1]["returned_on"], "2026-12-01");
    // Employees cannot write.
    assert_eq!(
        app.post(
            &sari,
            &format!("/employees/{id}/assets"),
            json!({ "name": "x", "handed_on": "2026-01-12" })
        )
        .await
        .status,
        StatusCode::FORBIDDEN
    );
    let list = app
        .get(&admin, &format!("/employees/{id}/assets"))
        .await
        .json();
    let key = list
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["name"] == "Kunci loker 14")
        .unwrap()["id"]
        .as_i64()
        .unwrap();
    assert_eq!(
        app.delete(&admin, &format!("/assets/{key}")).await.status,
        StatusCode::OK
    );
    assert_eq!(
        app.get(&admin, &format!("/employees/{id}/assets"))
            .await
            .json()
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

#[tokio::test]
async fn offboard_past_day_deactivates_now() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (id, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let r = app
        .post(
            &admin,
            &format!("/employees/{id}/offboard"),
            json!({ "last_day": "2026-12-05", "reason": "resigned" }),
        )
        .await;
    assert_eq!(
        r.status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&r.body)
    );
    assert_eq!(r.json()["scheduled"], false);
    let e = app.get(&admin, &format!("/employees/{id}")).await.json();
    assert_eq!(e["active"], false);
    assert_eq!(e["exit_reason"], "resigned");
    assert_eq!(
        app.get(&sari, "/me/today").await.status,
        StatusCode::UNAUTHORIZED
    );
}

#[tokio::test]
async fn offboard_future_day_schedules_then_task_finishes() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (id, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let asset = app
        .post(
            &admin,
            &format!("/employees/{id}/assets"),
            json!({ "name": "Seragam", "handed_on": "2026-01-12" }),
        )
        .await
        .json()["id"]
        .as_i64()
        .unwrap();
    let r = app
        .post(
            &admin,
            &format!("/employees/{id}/offboard"),
            json!({ "last_day": "2026-12-09", "reason": "contract_end", "note": "Kontrak tidak diperpanjang", "returned": [asset] }),
        )
        .await;
    assert_eq!(r.json()["scheduled"], true);
    let e = app.get(&admin, &format!("/employees/{id}")).await.json();
    assert_eq!(e["active"], true);
    assert_eq!(e["exit_date"], "2026-12-09");
    let a = app
        .get(&admin, &format!("/employees/{id}/assets"))
        .await
        .json();
    assert_eq!(a[0]["returned_on"], "2026-12-09");
    // Still works on the last day.
    haily::tasks::finish_exits(&app.state).await.unwrap();
    assert_eq!(app.get(&sari, "/me/today").await.status, StatusCode::OK);

    // The day after the last day the account is closed.
    app.clock.set(common::START + time::Duration::days(3));
    haily::tasks::finish_exits(&app.state).await.unwrap();
    let e = app.get(&admin, &format!("/employees/{id}")).await.json();
    assert_eq!(e["active"], false);
    assert_eq!(e["deactivated_at"], "2026-12-09");
    assert_eq!(
        app.get(&sari, "/me/today").await.status,
        StatusCode::UNAUTHORIZED
    );
}

#[tokio::test]
async fn offboard_can_be_cancelled_before_it_happens() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (id, _) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    app.post(
        &admin,
        &format!("/employees/{id}/offboard"),
        json!({ "last_day": "2026-12-31", "reason": "resigned" }),
    )
    .await;
    assert_eq!(
        app.post(
            &admin,
            &format!("/employees/{id}/offboard"),
            json!({ "last_day": "2026-12-31", "reason": "nope" })
        )
        .await
        .code(),
        "validation.invalid"
    );
    let r = app
        .post(
            &admin,
            &format!("/employees/{id}/offboard/cancel"),
            json!({}),
        )
        .await;
    assert_eq!(r.status, StatusCode::OK);
    let e = app.get(&admin, &format!("/employees/{id}")).await.json();
    assert_eq!(e["exit_date"], serde_json::Value::Null);
}

#[tokio::test]
async fn outstanding_assets_listed_after_exit() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (id, _) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let (other, _) = app.add_employee(&admin, loc, "Joko", "081377778888").await;
    for emp in [id, other] {
        app.post(
            &admin,
            &format!("/employees/{emp}/assets"),
            json!({ "name": "Kunci", "handed_on": "2026-01-12" }),
        )
        .await;
    }
    assert_eq!(
        app.get(&admin, "/assets/outstanding")
            .await
            .json()
            .as_array()
            .unwrap()
            .len(),
        0
    );
    app.post(
        &admin,
        &format!("/employees/{id}/offboard"),
        json!({ "last_day": "2026-12-31", "reason": "resigned" }),
    )
    .await;
    let out = app.get(&admin, "/assets/outstanding").await.json();
    assert_eq!(out.as_array().unwrap().len(), 1);
    assert_eq!(out[0]["employee_id"], id);
    assert_eq!(out[0]["exit_date"], "2026-12-31");
}
