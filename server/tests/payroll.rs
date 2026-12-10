//! M5: manual payroll, copy last month, publish/reopen, payslip visibility, PDF.

mod common;

use axum::http::StatusCode;
use common::TestApp;
use serde_json::json;

#[tokio::test]
async fn full_payroll_cycle() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (sari_id, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let (joko_id, joko) = app.add_employee(&admin, loc, "Joko", "081377778888").await;

    let list = app.get(&admin, "/payroll/periods").await.json();
    assert_eq!(list["next"], json!({ "year": 2026, "month": 12 }));
    let nov = app
        .post(
            &admin,
            "/payroll/periods",
            json!({ "year": 2026, "month": 11 }),
        )
        .await
        .json()["id"]
        .as_i64()
        .unwrap();
    assert_eq!(
        app.post(
            &admin,
            "/payroll/periods",
            json!({ "year": 2026, "month": 11 })
        )
        .await
        .code(),
        "payroll.period_exists"
    );

    let r = app
        .put(&admin, &format!("/payroll/periods/{nov}/items/{sari_id}"), json!({
            "base_salary": 4_000_000,
            "allowances": [{ "label": "Uang makan", "amount": 300_000 }, { "label": "Transport", "amount": 200_000 }, { "label": "", "amount": 0 }],
            "deductions": [{ "label": "BPJS Kesehatan", "amount": 150_000 }],
        }))
        .await;
    assert_eq!(
        r.status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&r.body)
    );
    assert_eq!(r.json()["take_home"], 4_350_000);
    let r = app
        .put(
            &admin,
            &format!("/payroll/periods/{nov}/items/{sari_id}"),
            json!({ "base_salary": 1, "allowances": [{ "label": "", "amount": 5 }] }),
        )
        .await;
    assert_eq!(r.code(), "payroll.line_label_required");
    assert_eq!(
        app.put(
            &admin,
            &format!("/payroll/periods/{nov}/items/{sari_id}"),
            json!({ "base_salary": -1 })
        )
        .await
        .json()["error"]["field"],
        "base_salary"
    );

    let d = app
        .get(&admin, &format!("/payroll/periods/{nov}"))
        .await
        .json();
    assert_eq!(d["totals"]["take_home"], 4_350_000);
    assert_eq!(d["totals"]["unfilled"], 1);
    assert!(d["rows"][0]["notes"]["attendance"].is_object());

    // Not visible before publishing.
    assert_eq!(
        app.get(&sari, "/me/payslips")
            .await
            .json()
            .as_array()
            .unwrap()
            .len(),
        0
    );
    assert_eq!(
        app.get(&sari, &format!("/payroll/periods/{nov}/slips/{sari_id}"))
            .await
            .status,
        StatusCode::NOT_FOUND
    );

    let r = app
        .post(
            &admin,
            &format!("/payroll/periods/{nov}/publish"),
            json!({}),
        )
        .await;
    assert_eq!(r.json()["slips"], 1);
    assert_eq!(
        app.put(
            &admin,
            &format!("/payroll/periods/{nov}/items/{joko_id}"),
            json!({ "base_salary": 1 })
        )
        .await
        .code(),
        "payroll.published"
    );

    let slips = app.get(&sari, "/me/payslips").await.json();
    assert_eq!(slips[0]["take_home"], 4_350_000);
    assert_eq!(slips[0]["corrected"], false);
    let s = app
        .get(&sari, &format!("/payroll/periods/{nov}/slips/{sari_id}"))
        .await
        .json();
    assert_eq!(s["item"]["allowances"].as_array().unwrap().len(), 2);
    let pdf = app
        .get(
            &sari,
            &format!("/payroll/periods/{nov}/slips/{sari_id}/pdf"),
        )
        .await;
    assert_eq!(pdf.status, StatusCode::OK);
    assert!(pdf.body.starts_with(b"%PDF-"));
    // Others cannot read it.
    assert_eq!(
        app.get(&joko, &format!("/payroll/periods/{nov}/slips/{sari_id}"))
            .await
            .status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        app.get(&joko, "/payroll/periods").await.status,
        StatusCode::FORBIDDEN
    );

    // Copy to December: only filled rows from November.
    let dec = app
        .post(
            &admin,
            "/payroll/periods",
            json!({ "year": 2026, "month": 12 }),
        )
        .await
        .json()["id"]
        .as_i64()
        .unwrap();
    assert_eq!(
        app.post(
            &admin,
            &format!("/payroll/periods/{dec}/copy-previous"),
            json!({})
        )
        .await
        .json()["copied"],
        1
    );
    let d = app
        .get(&admin, &format!("/payroll/periods/{dec}"))
        .await
        .json();
    assert_eq!(d["totals"]["take_home"], 4_350_000);

    // Reopen hides the slip until published again, then it is marked corrected.
    app.post(&admin, &format!("/payroll/periods/{nov}/reopen"), json!({}))
        .await;
    assert_eq!(
        app.get(&sari, "/me/payslips")
            .await
            .json()
            .as_array()
            .unwrap()
            .len(),
        0
    );
    app.put(
        &admin,
        &format!("/payroll/periods/{nov}/items/{sari_id}"),
        json!({ "base_salary": 4_100_000 }),
    )
    .await;
    app.post(
        &admin,
        &format!("/payroll/periods/{nov}/publish"),
        json!({}),
    )
    .await;
    let slips = app.get(&sari, "/me/payslips").await.json();
    assert_eq!(slips[0]["take_home"], 4_100_000);
    assert_eq!(slips[0]["corrected"], true);
    let n: i64 =
        sqlx::query_scalar("SELECT count(*) FROM activity_log WHERE action = 'payroll.reopened'")
            .fetch_one(&app.state.db)
            .await
            .unwrap();
    assert_eq!(n, 1);

    let x = app
        .get(&admin, &format!("/payroll/periods/{nov}/export"))
        .await;
    assert_eq!(&x.body[..2], b"PK");
}

#[tokio::test]
async fn reference_notes_do_not_change_amounts() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (sari_id, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    app.upload(
        &sari,
        "/me/requests",
        &[
            ("kind", "overtime"),
            ("start_date", "2026-12-07"),
            ("start_time", "22:00"),
            ("end_time", "01:00"),
            ("reason", "Stok"),
        ],
        None,
    )
    .await;
    let rid: i64 = sqlx::query_scalar("SELECT id FROM requests")
        .fetch_one(&app.state.db)
        .await
        .unwrap();
    app.post(&admin, &format!("/requests/{rid}/approve"), json!({}))
        .await;
    let dec = app
        .post(
            &admin,
            "/payroll/periods",
            json!({ "year": 2026, "month": 12 }),
        )
        .await
        .json()["id"]
        .as_i64()
        .unwrap();
    app.put(
        &admin,
        &format!("/payroll/periods/{dec}/items/{sari_id}"),
        json!({ "base_salary": 3_000_000 }),
    )
    .await;
    let d = app
        .get(&admin, &format!("/payroll/periods/{dec}"))
        .await
        .json();
    assert_eq!(
        d["rows"][0]["notes"]["overtime_minutes"], 180,
        "overnight overtime counts across midnight"
    );
    assert_eq!(d["rows"][0]["item"]["take_home"], 3_000_000);
    let m = app
        .get(&admin, "/attendance/monthly?month=2026-12")
        .await
        .json();
    assert_eq!(m["rows"][0]["counts"]["overtime_minutes"], 180);
    assert_eq!(
        app.post(
            &admin,
            &format!("/payroll/periods/{dec}/copy-previous"),
            json!({})
        )
        .await
        .code(),
        "payroll.no_previous"
    );
}

#[tokio::test]
async fn publishing_can_skip_the_notification() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (sari_id, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let id = app
        .post(
            &admin,
            "/payroll/periods",
            json!({ "year": 2026, "month": 12 }),
        )
        .await
        .json()["id"]
        .as_i64()
        .unwrap();
    app.put(
        &admin,
        &format!("/payroll/periods/{id}/items/{sari_id}"),
        json!({ "base_salary": 3_000_000 }),
    )
    .await;
    let r = app
        .post(
            &admin,
            &format!("/payroll/periods/{id}/publish"),
            json!({ "notify": false }),
        )
        .await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(app.get(&sari, "/notifications").await.json()["unread"], 0);
    assert_eq!(
        app.get(&sari, "/me/payslips").await.json()[0]["take_home"],
        3_000_000
    );
}
