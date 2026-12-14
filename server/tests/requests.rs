//! M4: leave balance, over-quota warning, approve/reject/cancel, on behalf, reimbursement.

mod common;

use axum::http::StatusCode;
use common::{Auth, TestApp, png};
use serde_json::json;

async fn leave(app: &TestApp, auth: &Auth, start: &str, end: &str) -> common::Res {
    app.upload(
        auth,
        "/me/requests",
        &[
            ("kind", "leave"),
            ("leave_type_id", "1"),
            ("start_date", start),
            ("end_date", end),
            ("reason", "Liburan"),
        ],
        None,
    )
    .await
}

#[tokio::test]
async fn leave_counts_working_days_and_balance() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (emp_id, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;

    // Thu 10 - Tue 15 Dec 2026: Sunday 13 is off -> 5 days.
    let r = leave(&app, &sari, "2026-12-10", "2026-12-15").await;
    assert_eq!(
        r.status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&r.body)
    );
    assert_eq!(r.json()["days"], 5);
    assert_eq!(r.json()["over_quota"], false);
    let id = r.json()["id"].as_i64().unwrap();

    let b = app.get(&sari, "/me/leave-balance").await.json();
    assert_eq!(b["balance"]["quota"], 12);
    assert_eq!(b["balance"]["pending"], 5);
    assert_eq!(b["balance"]["remaining"], 12);

    // Overlap is refused.
    assert_eq!(
        leave(&app, &sari, "2026-12-14", "2026-12-14").await.code(),
        "request.overlap"
    );
    // Only Sunday: no working days.
    assert_eq!(
        leave(&app, &sari, "2026-12-20", "2026-12-20").await.code(),
        "request.no_workdays"
    );

    let inbox = app.get(&admin, "/requests?status=pending").await.json();
    assert_eq!(inbox["pending"]["leave"], 1);
    let d = app.get(&admin, &format!("/requests/{id}")).await.json();
    assert_eq!(d["affected"].as_array().unwrap().len(), 5);

    assert_eq!(
        app.post(&admin, &format!("/requests/{id}/approve"), json!({}))
            .await
            .status,
        StatusCode::OK
    );
    assert_eq!(
        app.post(&admin, &format!("/requests/{id}/approve"), json!({}))
            .await
            .code(),
        "request.not_pending"
    );
    let b = app
        .get(&admin, &format!("/employees/{emp_id}/leave-balance"))
        .await
        .json();
    assert_eq!(b["balance"]["used"], 5);
    assert_eq!(b["balance"]["remaining"], 7);
    // Employee is told.
    let n: i64 =
        sqlx::query_scalar("SELECT count(*) FROM notifications WHERE kind = 'request_approved'")
            .fetch_one(&app.state.db)
            .await
            .unwrap();
    assert_eq!(n, 1);
}

#[tokio::test]
async fn over_quota_is_allowed_with_warning_and_goes_negative() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (emp_id, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    app.patch(
        &admin,
        &format!("/employees/{emp_id}"),
        json!({ "leave_quota": 2 }),
    )
    .await;
    let r = leave(&app, &sari, "2026-12-14", "2026-12-18").await;
    assert_eq!(r.json()["days"], 5);
    assert_eq!(r.json()["over_quota"], true);
    let id = r.json()["id"].as_i64().unwrap();
    let row = app.get(&admin, &format!("/requests/{id}")).await.json();
    assert_eq!(row["over_quota"], true);
    app.post(&admin, &format!("/requests/{id}/approve"), json!({}))
        .await;
    let b = app.get(&sari, "/me/leave-balance").await.json();
    assert_eq!(b["balance"]["remaining"], -3);
}

#[tokio::test]
async fn balance_resets_each_year() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (_, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    // Wed 30 Dec 2026 - Sat 2 Jan 2027: 2 days in 2026, 2 in 2027.
    let r = leave(&app, &sari, "2026-12-30", "2027-01-02").await;
    let id = r.json()["id"].as_i64().unwrap();
    app.post(&admin, &format!("/requests/{id}/approve"), json!({}))
        .await;
    assert_eq!(
        app.get(&sari, "/me/leave-balance?year=2026").await.json()["balance"]["used"],
        2
    );
    assert_eq!(
        app.get(&sari, "/me/leave-balance?year=2027").await.json()["balance"]["used"],
        2
    );
    assert_eq!(
        app.get(&sari, "/me/leave-balance?year=2028").await.json()["balance"]["remaining"],
        12
    );
}

#[tokio::test]
async fn reject_and_cancel() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (_, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let a = leave(&app, &sari, "2026-12-14", "2026-12-14").await.json()["id"]
        .as_i64()
        .unwrap();
    let b = leave(&app, &sari, "2026-12-15", "2026-12-15").await.json()["id"]
        .as_i64()
        .unwrap();
    app.post(
        &admin,
        &format!("/requests/{a}/reject"),
        json!({ "note": "Stok opname" }),
    )
    .await;
    let d = app.get(&sari, &format!("/requests/{a}")).await.json();
    assert_eq!(d["status"], "rejected");
    assert_eq!(d["decision_note"], "Stok opname");
    assert_eq!(
        app.post(&sari, &format!("/me/requests/{b}/cancel"), json!({}))
            .await
            .status,
        StatusCode::OK
    );
    assert_eq!(
        app.post(&sari, &format!("/me/requests/{a}/cancel"), json!({}))
            .await
            .code(),
        "request.not_pending"
    );
    // A rejected day can be requested again.
    assert_eq!(
        leave(&app, &sari, "2026-12-14", "2026-12-14").await.status,
        StatusCode::OK
    );
}

#[tokio::test]
async fn employees_see_only_their_own_requests() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (_, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let (_, joko) = app.add_employee(&admin, loc, "Joko", "081377778888").await;
    let id = leave(&app, &sari, "2026-12-14", "2026-12-14").await.json()["id"]
        .as_i64()
        .unwrap();
    assert_eq!(
        app.get(&joko, &format!("/requests/{id}")).await.status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        app.get(&joko, "/me/requests")
            .await
            .json()
            .as_array()
            .unwrap()
            .len(),
        0
    );
    assert_eq!(
        app.post(&joko, &format!("/requests/{id}/approve"), json!({}))
            .await
            .status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        app.post(&joko, &format!("/me/requests/{id}/cancel"), json!({}))
            .await
            .code(),
        "request.not_pending"
    );
}

#[tokio::test]
async fn on_behalf_is_approved_at_once_and_logged() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (emp_id, _) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let r = app
        .upload(
            &admin,
            "/requests",
            &[
                ("employee_id", &emp_id.to_string()),
                ("kind", "permit"),
                ("leave_type_id", "2"),
                ("start_date", "2026-12-08"),
                ("end_date", "2026-12-09"),
                ("reason", "Sakit, telepon"),
            ],
            None,
        )
        .await;
    assert_eq!(
        r.status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&r.body)
    );
    let id = r.json()["id"].as_i64().unwrap();
    let d = app.get(&admin, &format!("/requests/{id}")).await.json();
    assert_eq!(d["status"], "approved");
    assert_eq!(d["on_behalf"], true);
    let n: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM activity_log WHERE action = 'request.created_on_behalf'",
    )
    .fetch_one(&app.state.db)
    .await
    .unwrap();
    assert_eq!(n, 1);
}

#[tokio::test]
async fn overtime_and_reimbursement() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (_, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let r = app
        .upload(
            &sari,
            "/me/requests",
            &[
                ("kind", "overtime"),
                ("start_date", "2026-12-07"),
                ("start_time", "17:00"),
                ("end_time", "20:00"),
            ],
            None,
        )
        .await;
    assert_eq!(r.json()["error"]["field"], "reason");
    let r = app
        .upload(
            &sari,
            "/me/requests",
            &[
                ("kind", "overtime"),
                ("start_date", "2026-12-07"),
                ("start_time", "17:00"),
                ("end_time", "20:00"),
                ("reason", "Stok"),
            ],
            None,
        )
        .await;
    assert_eq!(r.status, StatusCode::OK);

    let receipt = png();
    let r = app
        .upload(
            &sari,
            "/me/requests",
            &[
                ("kind", "reimbursement"),
                ("start_date", "2026-12-07"),
                ("amount", "120.000"),
                ("category_id", "1"),
                ("reason", "Parkir"),
            ],
            Some(("struk.png", &receipt)),
        )
        .await;
    assert_eq!(
        r.status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&r.body)
    );
    let id = r.json()["id"].as_i64().unwrap();
    let d = app.get(&sari, &format!("/requests/{id}")).await.json();
    assert_eq!(d["amount"], 120000);
    assert_eq!(d["attachment_name"], "struk.jpg");
    assert_eq!(
        app.get(&sari, &format!("/requests/{id}/attachment"))
            .await
            .status,
        StatusCode::OK
    );
    assert_eq!(
        app.post(&admin, &format!("/requests/{id}/paid"), json!({}))
            .await
            .code(),
        "request.not_payable"
    );
    app.post(&admin, &format!("/requests/{id}/approve"), json!({}))
        .await;
    assert_eq!(
        app.get(&admin, "/requests").await.json()["unpaid_reimbursements"],
        1
    );
    app.post(&admin, &format!("/requests/{id}/paid"), json!({}))
        .await;
    assert_eq!(
        app.get(&admin, "/requests").await.json()["unpaid_reimbursements"],
        0
    );
    let r = app
        .upload(
            &sari,
            "/me/requests",
            &[
                ("kind", "reimbursement"),
                ("start_date", "2026-12-07"),
                ("amount", "-5"),
                ("category_id", "1"),
            ],
            None,
        )
        .await;
    assert_eq!(r.json()["error"]["field"], "amount");
}

#[tokio::test]
async fn preview_reports_days_without_saving() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (_, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let r = app
        .upload(
            &sari,
            "/requests/preview",
            &[
                ("kind", "leave"),
                ("leave_type_id", "1"),
                ("start_date", "2026-12-14"),
                ("end_date", "2026-12-16"),
            ],
            None,
        )
        .await;
    assert_eq!(r.json()["days"], 3);
    assert_eq!(r.json()["balance"]["remaining"], 12);
    assert_eq!(
        app.get(&sari, "/me/requests")
            .await
            .json()
            .as_array()
            .unwrap()
            .len(),
        0
    );
}

#[tokio::test]
async fn null_leave_quota_resets_to_business_default() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (emp_id, _) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let url = format!("/employees/{emp_id}");
    let default = app.get(&admin, &url).await.json()["leave_quota_effective"].clone();
    app.patch(&admin, &url, json!({ "leave_quota": 2 })).await;
    assert_eq!(
        app.get(&admin, &url).await.json()["leave_quota_effective"],
        2
    );
    // Absent leaves it alone; null clears the override.
    app.patch(&admin, &url, json!({ "name": "Sari W" })).await;
    assert_eq!(
        app.get(&admin, &url).await.json()["leave_quota_effective"],
        2
    );
    app.patch(&admin, &url, json!({ "leave_quota": null }))
        .await;
    let e = app.get(&admin, &url).await.json();
    assert_eq!(e["leave_quota"], serde_json::Value::Null);
    assert_eq!(e["leave_quota_effective"], default);
}

#[tokio::test]
async fn admin_cancels_an_approved_leave_and_the_balance_comes_back() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (_, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let id = leave(&app, &sari, "2026-12-14", "2026-12-15").await.json()["id"]
        .as_i64()
        .unwrap();
    let url = format!("/requests/{id}/cancel");
    // Only approved requests can be cancelled by an admin, and a reason is required.
    assert_eq!(
        app.post(&admin, &url, json!({ "note": "x" })).await.code(),
        "request.not_approved"
    );
    app.post(&admin, &format!("/requests/{id}/approve"), json!({}))
        .await;
    let left = |b: serde_json::Value| b["balance"]["remaining"].as_i64().unwrap();
    let before = left(app.get(&sari, "/me/leave-balance").await.json());
    assert_eq!(
        app.post(&admin, &url, json!({})).await.status,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(
        app.post(&sari, &url, json!({ "note": "x" })).await.status,
        StatusCode::FORBIDDEN
    );
    let r = app
        .post(&admin, &url, json!({ "note": "Toko tutup renovasi" }))
        .await;
    assert_eq!(r.status, StatusCode::OK);
    let d = app.get(&sari, &format!("/requests/{id}")).await.json();
    assert_eq!(d["status"], "cancelled");
    assert_eq!(d["decision_note"], "Toko tutup renovasi");
    assert_eq!(
        left(app.get(&sari, "/me/leave-balance").await.json()),
        before + 2
    );
    let n = app.get(&sari, "/notifications").await.json();
    assert_eq!(n["rows"][0]["kind"], "request_cancelled");
}

#[tokio::test]
async fn leave_skips_holidays() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (_, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    app.post(
        &admin,
        "/settings/holidays",
        json!({ "date": "2026-12-25", "name": "Hari Raya Natal" }),
    )
    .await;
    // Thu 24 - Mon 28 Dec: Fri 25 holiday, Sun 27 off -> Thu, Sat, Mon.
    let r = leave(&app, &sari, "2026-12-24", "2026-12-28").await;
    assert_eq!(
        r.status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&r.body)
    );
    assert_eq!(r.json()["days"], 3);
}

/// Sari clocks in at 07:52 on Fri 11 Dec 2026 and never clocks out.
async fn forgot_clock_out(app: &TestApp) -> (Auth, i64, Auth) {
    let (admin, loc) = app.setup_with_location().await;
    let (emp_id, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    app.clock
        .set(common::START + time::Duration::days(4) - time::Duration::minutes(8));
    let photo = png();
    let r = app
        .upload(
            &sari,
            "/me/clock",
            &[
                ("action", "in"),
                ("lat", "-6.2"),
                ("lng", "106.8"),
                ("accuracy", "12"),
            ],
            Some(("selfie.jpg", &photo)),
        )
        .await;
    assert_eq!(
        r.status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&r.body)
    );
    // Monday 14 Dec, 09:00 WIB.
    app.clock
        .set(common::START + time::Duration::days(7) + time::Duration::hours(1));
    (admin, emp_id, sari)
}

async fn correction(
    app: &TestApp,
    auth: &Auth,
    date: &str,
    which: &str,
    time: &str,
) -> common::Res {
    app.upload(
        auth,
        "/me/requests",
        &[
            ("kind", "correction"),
            ("work_date", date),
            ("which", which),
            ("time", time),
            ("reason", "HP mati sejak jam 4 sore"),
        ],
        None,
    )
    .await
}

async fn record_of(app: &TestApp, admin: &Auth, emp_id: i64, date: &str) -> serde_json::Value {
    let daily = app
        .get(admin, &format!("/attendance/daily?date={date}"))
        .await
        .json();
    daily["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["employee_id"] == emp_id)
        .unwrap()["record"]
        .clone()
}

#[tokio::test]
async fn correction_request_applies_on_approval() {
    let app = TestApp::new().await;
    let (admin, emp_id, sari) = forgot_clock_out(&app).await;
    let r = correction(&app, &sari, "2026-12-11", "out", "17:05").await;
    assert_eq!(
        r.status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&r.body)
    );
    let id = r.json()["id"].as_i64().unwrap();
    assert_eq!(
        correction(&app, &sari, "2026-12-11", "out", "17:10")
            .await
            .code(),
        "request.overlap"
    );

    let inbox = app.get(&admin, "/requests?status=pending").await.json();
    assert_eq!(inbox["pending"]["correction"], 1);
    let d = app.get(&admin, &format!("/requests/{id}")).await.json();
    assert_eq!(d["kind"], "correction");
    assert_eq!(d["payload"]["which"], "out");
    assert_eq!(d["payload"]["recorded"]["in_min"], 472);
    assert_eq!(d["end_min"], 1025);

    let r = app
        .post(&admin, &format!("/requests/{id}/approve"), json!({}))
        .await;
    assert_eq!(
        r.status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&r.body)
    );
    let rec = record_of(&app, &admin, emp_id, "2026-12-11").await;
    assert_eq!(rec["out_at"], "2026-12-11T10:05:00Z");
    assert_eq!(rec["corrected"], true);
    assert_eq!(rec["has_in_photo"], true, "the clock-in selfie is kept");
}

#[tokio::test]
async fn correction_keeps_other_side() {
    let app = TestApp::new().await;
    let (admin, emp_id, sari) = forgot_clock_out(&app).await;
    let before = record_of(&app, &admin, emp_id, "2026-12-11").await;
    let id = correction(&app, &sari, "2026-12-11", "out", "17:00")
        .await
        .json()["id"]
        .as_i64()
        .unwrap();
    app.post(&admin, &format!("/requests/{id}/approve"), json!({}))
        .await;
    let after = record_of(&app, &admin, emp_id, "2026-12-11").await;
    assert_eq!(
        after["in_at"], before["in_at"],
        "clock-in time is unchanged to the second"
    );
    assert_eq!(after["in_lat"], before["in_lat"]);
    assert_eq!(after["late_minutes"], 0);
}

#[tokio::test]
async fn correction_rejected_changes_nothing() {
    let app = TestApp::new().await;
    let (admin, emp_id, sari) = forgot_clock_out(&app).await;
    let id = correction(&app, &sari, "2026-12-11", "out", "17:05")
        .await
        .json()["id"]
        .as_i64()
        .unwrap();
    let r = app
        .post(
            &admin,
            &format!("/requests/{id}/reject"),
            json!({ "note": "Tidak ada bukti" }),
        )
        .await;
    assert_eq!(r.status, StatusCode::OK);
    let rec = record_of(&app, &admin, emp_id, "2026-12-11").await;
    assert_eq!(rec["out_at"], serde_json::Value::Null);
    assert_eq!(rec["corrected"], false);
}

#[tokio::test]
async fn correction_window_and_fields_are_checked() {
    let app = TestApp::new().await;
    let (_, _, sari) = forgot_clock_out(&app).await;
    assert_eq!(
        correction(&app, &sari, "2026-12-14", "out", "17:00")
            .await
            .code(),
        "request.correction_future"
    );
    assert_eq!(
        correction(&app, &sari, "2026-12-06", "in", "08:00")
            .await
            .code(),
        "request.correction_too_old"
    );
    assert_eq!(
        correction(&app, &sari, "2026-12-10", "out", "17:00")
            .await
            .code(),
        "attendance.out_without_in"
    );
    assert_eq!(
        correction(&app, &sari, "2026-12-11", "both", "17:00")
            .await
            .code(),
        "validation.invalid"
    );
}

async fn profile_change(app: &TestApp, auth: &Auth, fields: &[(&str, &str)]) -> common::Res {
    let mut all = vec![("kind", "profile")];
    all.extend_from_slice(fields);
    app.upload(auth, "/me/requests", &all, None).await
}

#[tokio::test]
async fn profile_change_updates_on_approval() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (emp_id, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    app.patch(
        &admin,
        &format!("/employees/{emp_id}"),
        json!({ "address": "Jl. Melati 12" }),
    )
    .await;
    let r = profile_change(
        &app,
        &sari,
        &[
            ("address", "Jl. Kenanga 4, Cimahi"),
            ("bank_name", "BCA"),
            ("bank_account", "7745 0921"),
            ("reason", "Pindah kos"),
        ],
    )
    .await;
    assert_eq!(
        r.status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&r.body)
    );
    let id = r.json()["id"].as_i64().unwrap();
    let d = app.get(&admin, &format!("/requests/{id}")).await.json();
    assert_eq!(d["kind"], "profile");
    assert_eq!(d["payload"]["changes"]["address"]["from"], "Jl. Melati 12");
    assert_eq!(
        d["payload"]["changes"]["address"]["to"],
        "Jl. Kenanga 4, Cimahi"
    );
    assert_eq!(
        d["payload"]["changes"]["bank_name"]["from"],
        serde_json::Value::Null
    );

    let r = app
        .post(&admin, &format!("/requests/{id}/approve"), json!({}))
        .await;
    assert_eq!(
        r.status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&r.body)
    );
    let e = app
        .get(&admin, &format!("/employees/{emp_id}"))
        .await
        .json();
    assert_eq!(e["address"], "Jl. Kenanga 4, Cimahi");
    assert_eq!(e["bank_account"], "7745 0921");
    let logged: String = sqlx::query_scalar(
        "SELECT details FROM activity_log WHERE action = 'employee.updated' ORDER BY id DESC LIMIT 1",
    )
    .fetch_one(&app.state.db)
    .await
    .unwrap();
    assert!(
        logged.contains("Jl. Melati 12"),
        "old value kept in the log: {logged}"
    );
}

#[tokio::test]
async fn profile_change_rejects_disallowed_field() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (_, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    assert_eq!(
        profile_change(&app, &sari, &[("position", "Manajer")])
            .await
            .code(),
        "request.field_not_allowed"
    );
    assert_eq!(
        profile_change(&app, &sari, &[("reason", "tidak ada")])
            .await
            .code(),
        "request.no_changes"
    );
    assert_eq!(
        profile_change(&app, &sari, &[("phone", "12")]).await.code(),
        "validation.invalid"
    );
}

#[tokio::test]
async fn profile_change_phone_taken_keeps_pending() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (_, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let id = profile_change(&app, &sari, &[("phone", "0813 7777 8888")])
        .await
        .json()["id"]
        .as_i64()
        .unwrap();
    app.add_employee(&admin, loc, "Joko", "081377778888").await;
    let r = app
        .post(&admin, &format!("/requests/{id}/approve"), json!({}))
        .await;
    assert_eq!(r.code(), "employee.phone_taken");
    let d = app.get(&admin, &format!("/requests/{id}")).await.json();
    assert_eq!(d["status"], "pending");
}

#[tokio::test]
async fn correction_approval_keeps_later_admin_fix() {
    let app = TestApp::new().await;
    let (admin, emp_id, sari) = forgot_clock_out(&app).await;
    let id = correction(&app, &sari, "2026-12-11", "out", "17:05")
        .await
        .json()["id"]
        .as_i64()
        .unwrap();
    // The admin fixes the clock-in before deciding the employee's request.
    let r = app
        .post(&admin, "/attendance/correct", json!({ "employee_id": emp_id, "work_date": "2026-12-11", "in_time": "07:30", "reason": "Salah catat" }))
        .await;
    assert_eq!(r.status, StatusCode::OK);
    app.post(&admin, &format!("/requests/{id}/approve"), json!({}))
        .await;
    let rec = record_of(&app, &admin, emp_id, "2026-12-11").await;
    assert_eq!(
        rec["in_at"], "2026-12-11T00:30:00Z",
        "the admin's 07:30 stays"
    );
    assert_eq!(rec["out_at"], "2026-12-11T10:05:00Z");
}

#[tokio::test]
async fn profile_change_cannot_remove_the_only_login() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (_, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    assert_eq!(
        profile_change(&app, &sari, &[("phone", "")]).await.code(),
        "validation.required"
    );
}

#[tokio::test]
async fn approving_twice_applies_once() {
    let app = TestApp::new().await;
    let (admin, _emp_id, sari) = forgot_clock_out(&app).await;
    let id = correction(&app, &sari, "2026-12-11", "out", "17:05")
        .await
        .json()["id"]
        .as_i64()
        .unwrap();
    assert_eq!(
        app.post(&admin, &format!("/requests/{id}/approve"), json!({}))
            .await
            .status,
        StatusCode::OK
    );
    assert_eq!(
        app.post(&admin, &format!("/requests/{id}/approve"), json!({}))
            .await
            .code(),
        "request.not_pending"
    );
}
