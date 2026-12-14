//! v1.1: surveys (named or anonymous), answers and results.

mod common;

use axum::http::StatusCode;
use common::{Auth, TestApp};
use serde_json::{Value, json};

fn body(anonymous: bool) -> Value {
    json!({
        "title": "Ukuran seragam 2027",
        "anonymous": anonymous,
        "closes_on": "2026-12-20",
        "questions": [
            { "kind": "choice", "prompt": "Ukuran baju", "options": ["S", "M", "L"], "required": true },
            { "kind": "text", "prompt": "Ukuran celana", "required": true },
            { "kind": "scale", "prompt": "Seberapa nyaman?", "required": false }
        ]
    })
}

async fn open_survey(app: &TestApp, admin: &Auth, anonymous: bool) -> (i64, Vec<i64>) {
    let r = app.post(admin, "/surveys", body(anonymous)).await;
    assert_eq!(
        r.status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&r.body)
    );
    let id = r.json()["id"].as_i64().unwrap();
    assert_eq!(
        app.post(admin, &format!("/surveys/{id}/open"), json!({}))
            .await
            .status,
        StatusCode::OK
    );
    let s = app.get(admin, &format!("/surveys/{id}")).await.json();
    let qs = s["questions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|q| q["id"].as_i64().unwrap())
        .collect();
    (id, qs)
}

async fn answer(app: &TestApp, auth: &Auth, id: i64, qs: &[i64], vals: [&str; 3]) -> common::Res {
    let answers: Vec<Value> = qs
        .iter()
        .zip(vals)
        .filter(|(_, v)| !v.is_empty())
        .map(|(q, v)| json!({ "question_id": q, "value": v }))
        .collect();
    app.post(
        auth,
        &format!("/surveys/{id}/responses"),
        json!({ "answers": answers }),
    )
    .await
}

#[tokio::test]
async fn survey_flow_named() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (_, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let (_, joko) = app.add_employee(&admin, loc, "Joko", "081377778888").await;
    let (_, rina) = app.add_employee(&admin, loc, "Rina", "081399990000").await;
    let (id, qs) = open_survey(&app, &admin, false).await;

    let mine = app.get(&sari, "/surveys").await.json();
    assert_eq!(mine[0]["answered"], false);
    let r = answer(&app, &sari, id, &qs, ["M", "32", "4"]).await;
    assert_eq!(
        r.status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&r.body)
    );
    answer(&app, &joko, id, &qs, ["M", "30", ""]).await;
    assert_eq!(app.get(&sari, "/surveys").await.json()[0]["answered"], true);

    let res = app
        .get(&admin, &format!("/surveys/{id}/results"))
        .await
        .json();
    assert_eq!(res["answered"], 2);
    assert_eq!(res["audience"], 3);
    assert_eq!(
        res["questions"][0]["tally"],
        json!([["S", 0], ["M", 2], ["L", 0]])
    );
    assert_eq!(res["questions"][1]["answers"][0]["name"], "Sari");
    assert_eq!(res["questions"][1]["answers"][1]["value"], "30");
    assert_eq!(res["questions"][2]["average"], 4.0);
    assert_eq!(res["pending"], json!([{ "name": "Rina" }]));
    let _ = rina;
}

#[tokio::test]
async fn survey_anonymous_has_no_names() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (_, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let (id, qs) = open_survey(&app, &admin, true).await;
    answer(&app, &sari, id, &qs, ["L", "Ukuran 34 ya", "5"]).await;
    let res = app.get(&admin, &format!("/surveys/{id}/results")).await;
    let text = String::from_utf8_lossy(&res.body).to_string();
    assert!(!text.contains("Sari"), "{text}");
    assert!(res.json().get("pending").is_none());
    assert_eq!(
        res.json()["questions"][1]["answers"][0]["value"],
        "Ukuran 34 ya"
    );
    let user_id: Option<i64> = sqlx::query_scalar("SELECT user_id FROM survey_responses")
        .fetch_one(&app.state.db)
        .await
        .unwrap();
    assert_eq!(user_id, None);
    let export = app.get(&admin, &format!("/surveys/{id}/export")).await;
    assert_eq!(export.status, StatusCode::OK);
}

#[tokio::test]
async fn answer_twice_rejected_and_required_checked() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (_, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let (id, qs) = open_survey(&app, &admin, false).await;
    assert_eq!(
        answer(&app, &sari, id, &qs, ["M", "", ""]).await.code(),
        "survey.answer_required"
    );
    assert_eq!(
        answer(&app, &sari, id, &qs, ["XL", "30", ""]).await.code(),
        "survey.invalid_answer"
    );
    assert_eq!(
        answer(&app, &sari, id, &qs, ["M", "30", ""]).await.status,
        StatusCode::OK
    );
    assert_eq!(
        answer(&app, &sari, id, &qs, ["M", "30", ""]).await.code(),
        "survey.already_answered"
    );
}

#[tokio::test]
async fn closed_by_date_rejects_answers() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (_, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let (id, qs) = open_survey(&app, &admin, false).await;
    app.clock.set(common::START + time::Duration::days(14));
    assert_eq!(
        answer(&app, &sari, id, &qs, ["M", "30", ""]).await.code(),
        "survey.closed"
    );
    assert_eq!(
        app.get(&admin, "/surveys").await.json()[0]["status"],
        "closed"
    );
    assert_eq!(
        app.get(&sari, "/surveys")
            .await
            .json()
            .as_array()
            .unwrap()
            .len(),
        0
    );
}

#[tokio::test]
async fn edit_after_open_rejected() {
    let app = TestApp::new().await;
    let (admin, _) = app.setup_with_location().await;
    let (id, _) = open_survey(&app, &admin, false).await;
    assert_eq!(
        app.put(&admin, &format!("/surveys/{id}"), body(true))
            .await
            .code(),
        "survey.not_draft"
    );
    assert_eq!(
        app.delete(&admin, &format!("/surveys/{id}")).await.code(),
        "survey.not_draft"
    );
}

#[tokio::test]
async fn survey_needs_valid_questions() {
    let app = TestApp::new().await;
    let (admin, _) = app.setup_with_location().await;
    let mut b = body(false);
    b["questions"] = json!([]);
    assert_eq!(
        app.post(&admin, "/surveys", b).await.code(),
        "survey.no_questions"
    );
    let mut b = body(false);
    b["questions"][0]["options"] = json!(["Satu"]);
    assert_eq!(
        app.post(&admin, "/surveys", b).await.code(),
        "survey.choice_options"
    );
}
