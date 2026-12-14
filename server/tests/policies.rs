//! v1.1: company policies with versioned read confirmations.

mod common;

use axum::http::StatusCode;
use common::{Auth, TestApp};
use serde_json::json;

async fn create(app: &TestApp, admin: &Auth, fields: &[(&str, &str)]) -> common::Res {
    app.upload(admin, "/policies", fields, None).await
}

#[tokio::test]
async fn policy_version_bumps_and_ack_resets() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (_, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let r = create(
        &app,
        &admin,
        &[("title", "Jam kerja & istirahat"), ("body", "Masuk 08.00.")],
    )
    .await;
    assert_eq!(
        r.status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&r.body)
    );
    let id = r.json()["id"].as_i64().unwrap();

    let mine = app.get(&sari, "/policies").await.json();
    assert_eq!(mine[0]["acked"], false);
    assert_eq!(mine[0]["version"], 1);
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM notifications WHERE kind = 'policy_new'")
        .fetch_one(&app.state.db)
        .await
        .unwrap();
    assert_eq!(n, 1);

    assert_eq!(
        app.post(&sari, &format!("/policies/{id}/ack"), json!({}))
            .await
            .status,
        StatusCode::OK
    );
    assert_eq!(app.get(&admin, "/policies").await.json()[0]["acked"], 1);
    assert_eq!(app.get(&sari, "/policies").await.json()[0]["acked"], true);

    // A title-only change of whitespace is no change; a body change is a new version.
    let r = app
        .upload(
            &admin,
            &format!("/policies/{id}"),
            &[
                ("title", "Jam kerja & istirahat"),
                ("body", "Masuk 08.00. Istirahat 12.00."),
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
    let admin_list = app.get(&admin, "/policies").await.json();
    assert_eq!(admin_list[0]["version"], 2);
    assert_eq!(admin_list[0]["acked"], 0);
    assert_eq!(app.get(&sari, "/policies").await.json()[0]["acked"], false);
    let acks = app
        .get(&admin, &format!("/policies/{id}/acks"))
        .await
        .json();
    assert_eq!(acks["pending"][0]["name"], "Sari");
}

#[tokio::test]
async fn location_policy_hidden_from_other_location() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let other = app
        .post(
            &admin,
            "/settings/locations",
            json!({ "name": "Cabang", "lat": -6.3, "lng": 106.9, "radius_m": 100 }),
        )
        .await
        .json()["id"]
        .as_i64()
        .unwrap();
    let (_, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let id = create(
        &app,
        &admin,
        &[
            ("title", "SOP cabang"),
            ("body", "x"),
            ("location_id", &other.to_string()),
        ],
    )
    .await
    .json()["id"]
        .as_i64()
        .unwrap();
    assert_eq!(
        app.get(&sari, "/policies")
            .await
            .json()
            .as_array()
            .unwrap()
            .len(),
        0
    );
    assert_eq!(
        app.get(&sari, &format!("/policies/{id}")).await.status,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        app.get(&admin, "/policies")
            .await
            .json()
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

#[tokio::test]
async fn title_only_whitespace_rejected() {
    let app = TestApp::new().await;
    let (admin, _) = app.setup_with_location().await;
    assert_eq!(
        create(&app, &admin, &[("title", "  "), ("body", "x")])
            .await
            .code(),
        "validation.required"
    );
}

#[tokio::test]
async fn new_attachment_is_a_new_version() {
    let app = TestApp::new().await;
    let (admin, _) = app.setup_with_location().await;
    let id = create(
        &app,
        &admin,
        &[("title", "Peraturan"), ("body", "Lihat lampiran.")],
    )
    .await
    .json()["id"]
        .as_i64()
        .unwrap();
    let pdf = b"%PDF-1.4\n%%EOF\n".to_vec();
    let r = app
        .upload(
            &admin,
            &format!("/policies/{id}"),
            &[("title", "Peraturan"), ("body", "Lihat lampiran.")],
            Some(("peraturan.pdf", &pdf)),
        )
        .await;
    assert_eq!(
        r.status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&r.body)
    );
    assert_eq!(app.get(&admin, "/policies").await.json()[0]["version"], 2);
}

#[tokio::test]
async fn admin_who_is_an_employee_sees_own_ack() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    app.post(&admin, "/employees", json!({ "user_id": 1, "position": "Pemilik", "location_id": loc, "employment_type": "permanent" }))
        .await;
    let (_, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let id = create(&app, &admin, &[("title", "Jam kerja"), ("body", "x")])
        .await
        .json()["id"]
        .as_i64()
        .unwrap();
    app.post(&sari, &format!("/policies/{id}/ack"), json!({}))
        .await;
    assert_eq!(
        app.get(&admin, "/policies?mine=1").await.json()[0]["acked"],
        false
    );
    assert_eq!(
        app.get(&admin, &format!("/policies/{id}?mine=1"))
            .await
            .json()["acked"],
        false
    );
}
