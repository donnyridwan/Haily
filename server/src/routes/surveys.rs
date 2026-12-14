//! Surveys: an admin asks employees questions from their phone. Named surveys
//! show who answered what; anonymous ones keep no link between a person and
//! their answers (who answered is kept apart, only to stop double answers).

use axum::extract::{Path, Query, State};
use axum::response::Response;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::SqlitePool;

use crate::AppState;
use crate::activity;
use crate::auth::{AdminUser, CurrentUser};
use crate::error::{ApiError, ApiResult};
use crate::extract::{JsonBody, optional_text, required_text};
use crate::routes::policies::Mine;
use crate::routes::{business, ok};
use crate::rules::survey::{self, Kind};
use crate::timeutil::{fmt_date, fmt_ts, local_date, parse_date};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/surveys", get(list).post(create))
        .route("/surveys/{id}", get(read_one).put(replace).delete(remove))
        .route("/surveys/{id}/open", post(open))
        .route("/surveys/{id}/close", post(close))
        .route("/surveys/{id}/responses", post(respond))
        .route("/surveys/{id}/results", get(results))
        .route("/surveys/{id}/export", get(export))
}

#[derive(Serialize, sqlx::FromRow)]
struct Survey {
    id: i64,
    title: String,
    description: String,
    location_id: Option<i64>,
    location_name: Option<String>,
    anonymous: bool,
    status: String,
    closes_on: Option<String>,
    question_count: i64,
    answered: i64,
    audience: i64,
    /// The current user has answered.
    answered_me: bool,
}

#[derive(Serialize, Deserialize, sqlx::FromRow, Clone)]
struct Question {
    #[serde(default)]
    id: i64,
    kind: String,
    prompt: String,
    #[serde(default)]
    #[sqlx(json)]
    options: Vec<String>,
    #[serde(default = "yes")]
    required: bool,
}

fn yes() -> bool {
    true
}

const SELECT: &str = "SELECT s.id, s.title, s.description, s.location_id, l.name AS location_name, s.anonymous,
    s.status, s.closes_on,
    (SELECT count(*) FROM survey_questions q WHERE q.survey_id = s.id) AS question_count,
    (SELECT count(*) FROM survey_participants p WHERE p.survey_id = s.id) AS answered,
    (SELECT count(*) FROM employees e WHERE e.active = 1 AND (s.location_id IS NULL OR e.location_id = s.location_id)) AS audience,
    EXISTS (SELECT 1 FROM survey_participants p WHERE p.survey_id = s.id AND p.user_id = ?1) AS answered_me
    FROM surveys s LEFT JOIN locations l ON l.id = s.location_id";

async fn today(state: &AppState) -> ApiResult<String> {
    let biz = business(&state.db).await?;
    Ok(fmt_date(local_date(state.clock.now(), &biz.timezone)))
}

/// An open survey past its closing date reads as closed.
fn effective(mut s: Survey, today: &str) -> Survey {
    if s.status == "open" && s.closes_on.as_deref().is_some_and(|d| d < today) {
        s.status = "closed".into();
    }
    s
}

fn shape(s: Survey, admin: bool) -> Value {
    let mut v = serde_json::to_value(&s).unwrap_or(Value::Null);
    if let Some(o) = v.as_object_mut() {
        if !admin {
            o.insert("answered".into(), json!(s.answered_me));
            o.remove("audience");
        }
        o.remove("answered_me");
    }
    v
}

/// Does the survey reach this user (everyone, or their location)?
async fn in_scope(db: &SqlitePool, user_id: i64, location_id: Option<i64>) -> ApiResult<bool> {
    let loc: Option<i64> =
        sqlx::query_scalar("SELECT location_id FROM employees WHERE user_id = ? AND active = 1")
            .bind(user_id)
            .fetch_optional(db)
            .await?;
    Ok(loc.is_some() && (location_id.is_none() || location_id == loc))
}

async fn list(
    State(state): State<AppState>,
    user: CurrentUser,
    Query(q): Query<Mine>,
) -> ApiResult<Json<Vec<Value>>> {
    let admin = q.admin(&user);
    let today = today(&state).await?;
    let rows: Vec<Survey> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{SELECT} ORDER BY s.created_at DESC, s.id DESC"
    )))
    .bind(user.id)
    .fetch_all(&state.db)
    .await?;
    let mut out = Vec::new();
    for s in rows.into_iter().map(|s| effective(s, &today)) {
        if admin {
            out.push(shape(s, true));
        } else if s.status == "open" && in_scope(&state.db, user.id, s.location_id).await? {
            out.push(shape(s, false));
        }
    }
    Ok(Json(out))
}

async fn find(state: &AppState, user: &CurrentUser, admin: bool, id: i64) -> ApiResult<Survey> {
    let s: Survey = sqlx::query_as(sqlx::AssertSqlSafe(format!("{SELECT} WHERE s.id = ?2")))
        .bind(user.id)
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(ApiError::not_found)?;
    let s = effective(s, &today(state).await?);
    if !admin && (s.status == "draft" || !in_scope(&state.db, user.id, s.location_id).await?) {
        return Err(ApiError::not_found());
    }
    Ok(s)
}

async fn questions(db: &SqlitePool, id: i64) -> ApiResult<Vec<Question>> {
    Ok(sqlx::query_as("SELECT id, kind, prompt, options, required FROM survey_questions WHERE survey_id = ? ORDER BY position, id")
        .bind(id)
        .fetch_all(db)
        .await?)
}

async fn read_one(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<i64>,
    Query(q): Query<Mine>,
) -> ApiResult<Json<Value>> {
    let admin = q.admin(&user);
    let s = find(&state, &user, admin, id).await?;
    let mut v = shape(s, admin);
    v["questions"] = json!(questions(&state.db, id).await?);
    Ok(Json(v))
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct SurveyBody {
    title: String,
    description: Option<String>,
    location_id: Option<i64>,
    anonymous: bool,
    closes_on: Option<String>,
    questions: Vec<Question>,
}

struct Checked {
    title: String,
    description: String,
    closes_on: Option<String>,
    questions: Vec<Question>,
}

async fn check(state: &AppState, b: SurveyBody) -> ApiResult<Checked> {
    let title = required_text(&b.title, "title", 120)?;
    let description =
        optional_text(b.description.as_deref(), "description", 1000)?.unwrap_or_default();
    let closes_on = match b
        .closes_on
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(d) => Some(
            parse_date(d)
                .map(fmt_date)
                .ok_or(ApiError::invalid("closes_on"))?,
        ),
        None => None,
    };
    if let Some(l) = b.location_id {
        let found: Option<i64> =
            sqlx::query_scalar("SELECT id FROM locations WHERE id = ? AND active = 1")
                .bind(l)
                .fetch_optional(&state.db)
                .await?;
        found.ok_or(ApiError::invalid("location_id"))?;
    }
    if b.questions.is_empty() {
        return Err(ApiError::validation("questions", "survey.no_questions"));
    }
    if b.questions.len() > 30 {
        return Err(ApiError::invalid("questions"));
    }
    let mut questions = Vec::new();
    for q in b.questions {
        let kind = Kind::parse(&q.kind).ok_or(ApiError::invalid("questions"))?;
        let prompt = required_text(&q.prompt, "questions", 300)?;
        let options: Vec<String> = if kind == Kind::Choice {
            let o: Vec<String> = q
                .options
                .iter()
                .map(|o| o.trim().to_string())
                .filter(|o| !o.is_empty())
                .collect();
            if !(2..=10).contains(&o.len()) || o.iter().any(|x| x.chars().count() > 100) {
                return Err(ApiError::validation("questions", "survey.choice_options"));
            }
            o
        } else {
            Vec::new()
        };
        questions.push(Question {
            id: 0,
            kind: q.kind,
            prompt,
            options,
            required: q.required,
        });
    }
    Ok(Checked {
        title,
        description,
        closes_on,
        questions,
    })
}

async fn write_questions(
    tx: &mut sqlx::SqliteConnection,
    id: i64,
    qs: &[Question],
) -> ApiResult<()> {
    sqlx::query("DELETE FROM survey_questions WHERE survey_id = ?")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    for (i, q) in qs.iter().enumerate() {
        sqlx::query("INSERT INTO survey_questions (survey_id, position, kind, prompt, options, required) VALUES (?, ?, ?, ?, ?, ?)")
            .bind(id)
            .bind(i as i64)
            .bind(&q.kind)
            .bind(&q.prompt)
            .bind(json!(q.options).to_string())
            .bind(q.required)
            .execute(&mut *tx)
            .await?;
    }
    Ok(())
}

async fn create(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    JsonBody(b): JsonBody<SurveyBody>,
) -> ApiResult<Json<Value>> {
    let (location, anonymous) = (b.location_id, b.anonymous);
    let c = check(&state, b).await?;
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO surveys (title, description, location_id, anonymous, closes_on, created_by, created_at)
         VALUES (?, ?, ?, ?, ?, ?, ?) RETURNING id",
    )
    .bind(&c.title)
    .bind(&c.description)
    .bind(location)
    .bind(anonymous)
    .bind(&c.closes_on)
    .bind(admin.id)
    .bind(fmt_ts(now))
    .fetch_one(&mut *tx)
    .await?;
    write_questions(&mut tx, id, &c.questions).await?;
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "survey.created",
        Some(("survey", id)),
        json!({ "title": c.title }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "id": id })))
}

async fn draft_status(db: &SqlitePool, id: i64) -> ApiResult<()> {
    let status: String = sqlx::query_scalar("SELECT status FROM surveys WHERE id = ?")
        .bind(id)
        .fetch_optional(db)
        .await?
        .ok_or_else(ApiError::not_found)?;
    if status != "draft" {
        return Err(ApiError::conflict("survey.not_draft"));
    }
    Ok(())
}

/// Drafts only: answers would not match changed questions, and anonymity is a promise.
async fn replace(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<i64>,
    JsonBody(b): JsonBody<SurveyBody>,
) -> ApiResult<Json<Value>> {
    draft_status(&state.db, id).await?;
    let (location, anonymous) = (b.location_id, b.anonymous);
    let c = check(&state, b).await?;
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    sqlx::query("UPDATE surveys SET title = ?, description = ?, location_id = ?, anonymous = ?, closes_on = ? WHERE id = ?")
        .bind(&c.title)
        .bind(&c.description)
        .bind(location)
        .bind(anonymous)
        .bind(&c.closes_on)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    write_questions(&mut tx, id, &c.questions).await?;
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "survey.updated",
        Some(("survey", id)),
        json!({ "title": c.title }),
    )
    .await?;
    tx.commit().await?;
    Ok(ok())
}

async fn remove(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<Value>> {
    draft_status(&state.db, id).await?;
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    let title: String = sqlx::query_scalar("DELETE FROM surveys WHERE id = ? RETURNING title")
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "survey.deleted",
        Some(("survey", id)),
        json!({ "title": title }),
    )
    .await?;
    tx.commit().await?;
    Ok(ok())
}

async fn open(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<Value>> {
    draft_status(&state.db, id).await?;
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    let (title, location): (String, Option<i64>) =
        sqlx::query_as("UPDATE surveys SET status = 'open', opened_at = ? WHERE id = ? RETURNING title, location_id")
            .bind(fmt_ts(now))
            .bind(id)
            .fetch_one(&mut *tx)
            .await?;
    let users: Vec<i64> = sqlx::query_scalar(
        "SELECT user_id FROM employees WHERE active = 1 AND (?1 IS NULL OR location_id = ?1) AND user_id != ?2",
    )
    .bind(location)
    .bind(admin.id)
    .fetch_all(&mut *tx)
    .await?;
    for u in users {
        activity::notify(
            &mut tx,
            now,
            u,
            "survey_open",
            json!({ "title": title }),
            Some(&format!("/me/surveys/{id}")),
        )
        .await?;
    }
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "survey.opened",
        Some(("survey", id)),
        json!({ "title": title }),
    )
    .await?;
    tx.commit().await?;
    Ok(ok())
}

async fn close(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    let title: Option<String> =
        sqlx::query_scalar("UPDATE surveys SET status = 'closed', closed_at = ? WHERE id = ? AND status = 'open' RETURNING title")
            .bind(fmt_ts(now))
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?;
    let title = title.ok_or(ApiError::conflict("survey.not_open"))?;
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "survey.closed",
        Some(("survey", id)),
        json!({ "title": title }),
    )
    .await?;
    tx.commit().await?;
    Ok(ok())
}

#[derive(Deserialize)]
struct Answer {
    question_id: i64,
    value: String,
}

#[derive(Deserialize)]
struct ResponseBody {
    answers: Vec<Answer>,
}

async fn respond(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<i64>,
    JsonBody(b): JsonBody<ResponseBody>,
) -> ApiResult<Json<Value>> {
    let s = find(&state, &user, user.is_admin, id).await?;
    if s.status != "open" {
        return Err(ApiError::conflict("survey.closed"));
    }
    if !in_scope(&state.db, user.id, s.location_id).await? {
        return Err(ApiError::not_found());
    }
    if s.answered_me {
        return Err(ApiError::conflict("survey.already_answered"));
    }
    let qs = questions(&state.db, id).await?;
    let mut clean = Vec::new();
    for q in &qs {
        let value = b
            .answers
            .iter()
            .find(|a| a.question_id == q.id)
            .map(|a| a.value.trim())
            .filter(|v| !v.is_empty());
        match value {
            None if q.required => {
                return Err(ApiError::validation("answers", "survey.answer_required"));
            }
            None => {}
            Some(v) => {
                let kind = Kind::parse(&q.kind).ok_or_else(ApiError::internal)?;
                if !survey::valid_answer(kind, &q.options, v) {
                    return Err(ApiError::validation("answers", "survey.invalid_answer"));
                }
                clean.push((q.id, v.to_string()));
            }
        }
    }
    let now = fmt_ts(state.clock.now());
    let mut tx = state.db.begin().await?;
    let first =
        sqlx::query("INSERT OR IGNORE INTO survey_participants (survey_id, user_id) VALUES (?, ?)")
            .bind(id)
            .bind(user.id)
            .execute(&mut *tx)
            .await?;
    if first.rows_affected() == 0 {
        return Err(ApiError::conflict("survey.already_answered"));
    }
    let response: i64 =
        sqlx::query_scalar("INSERT INTO survey_responses (survey_id, user_id, submitted_at) VALUES (?, ?, ?) RETURNING id")
            .bind(id)
            .bind((!s.anonymous).then_some(user.id))
            .bind(&now)
            .fetch_one(&mut *tx)
            .await?;
    for (q, v) in clean {
        sqlx::query(
            "INSERT INTO survey_answers (response_id, question_id, value) VALUES (?, ?, ?)",
        )
        .bind(response)
        .bind(q)
        .bind(v)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(ok())
}

/// Answers per question with the answering name (NULL for anonymous surveys).
async fn answer_rows(db: &SqlitePool, id: i64) -> ApiResult<Vec<(i64, String, Option<String>)>> {
    Ok(sqlx::query_as(
        "SELECT a.question_id, a.value, u.name FROM survey_answers a
         JOIN survey_responses r ON r.id = a.response_id LEFT JOIN users u ON u.id = r.user_id
         WHERE r.survey_id = ? ORDER BY r.submitted_at, r.id",
    )
    .bind(id)
    .fetch_all(db)
    .await?)
}

/// Per question: count, tally/average, and for named surveys the written answers.
/// Anonymous surveys show totals only (PRD: "hanya menampilkan rekap").
async fn summary(db: &SqlitePool, s: &Survey) -> ApiResult<Vec<Value>> {
    let qs = questions(db, s.id).await?;
    let rows = answer_rows(db, s.id).await?;
    Ok(qs
        .iter()
        .map(|q| {
            let mine: Vec<&(i64, String, Option<String>)> =
                rows.iter().filter(|r| r.0 == q.id).collect();
            let values: Vec<&str> = mine.iter().map(|r| r.1.as_str()).collect();
            let mut v =
                json!({ "id": q.id, "kind": q.kind, "prompt": q.prompt, "count": values.len() });
            match Kind::parse(&q.kind) {
                Some(Kind::Choice) => v["tally"] = json!(survey::tally(&q.options, &values)),
                Some(Kind::Scale) => {
                    let opts: Vec<String> = survey::SCALE.iter().map(|s| s.to_string()).collect();
                    v["tally"] = json!(survey::tally(&opts, &values));
                    v["average"] = json!(survey::average(&values));
                }
                _ if !s.anonymous => {
                    v["answers"] = json!(
                        mine.iter()
                            .map(|r| json!({ "name": r.2, "value": r.1 }))
                            .collect::<Vec<_>>()
                    );
                }
                _ => {}
            }
            v
        })
        .collect())
}

async fn results(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let s = find(&state, &admin, true, id).await?;
    let out = summary(&state.db, &s).await?;
    let mut res =
        json!({ "survey": shape(s, true), "answered": 0, "audience": 0, "questions": out });
    res["answered"] = res["survey"]["answered"].clone();
    res["audience"] = res["survey"]["audience"].clone();
    if res["survey"]["anonymous"] == json!(false) {
        let pending: Vec<String> = sqlx::query_scalar(
            "SELECT u.name FROM surveys s JOIN employees e ON e.active = 1 AND (s.location_id IS NULL OR e.location_id = s.location_id)
             JOIN users u ON u.id = e.user_id
             WHERE s.id = ? AND NOT EXISTS (SELECT 1 FROM survey_participants p WHERE p.survey_id = s.id AND p.user_id = e.user_id)
             ORDER BY u.name",
        )
        .bind(id)
        .fetch_all(&state.db)
        .await?;
        res["pending"] = json!(
            pending
                .into_iter()
                .map(|n| json!({ "name": n }))
                .collect::<Vec<_>>()
        );
    }
    Ok(Json(res))
}

/// One row per response; the name column only for named surveys.
async fn export(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<i64>,
) -> ApiResult<Response> {
    use crate::xlsx::Cell::{N, T};
    let s = find(&state, &admin, true, id).await?;
    if s.anonymous {
        // Totals only: one row per answer option (written answers are counted, not listed).
        let mut rows = Vec::new();
        for q in summary(&state.db, &s).await? {
            let prompt = q["prompt"].as_str().unwrap_or_default().to_string();
            match q["tally"].as_array() {
                Some(tally) => rows.extend(tally.iter().map(|t| {
                    vec![
                        T(prompt.clone()),
                        T(t[0].as_str().unwrap_or_default().to_string()),
                        N(t[1].as_i64().unwrap_or(0)),
                    ]
                })),
                None => rows.push(vec![
                    T(prompt),
                    T(String::new()),
                    N(q["count"].as_i64().unwrap_or(0)),
                ]),
            }
        }
        let bytes = crate::xlsx::build("Survei", &["Pertanyaan", "Jawaban", "Jumlah"], &rows)?;
        return Ok(crate::xlsx::response(bytes, &format!("survei-{id}.xlsx")));
    }
    let qs = questions(&state.db, id).await?;
    let responses: Vec<(i64, Option<String>)> = sqlx::query_as(
        "SELECT r.id, u.name FROM survey_responses r LEFT JOIN users u ON u.id = r.user_id WHERE r.survey_id = ? ORDER BY r.submitted_at, r.id",
    )
    .bind(id)
    .fetch_all(&state.db)
    .await?;
    let answers: Vec<(i64, i64, String)> = sqlx::query_as(
        "SELECT a.response_id, a.question_id, a.value FROM survey_answers a JOIN survey_responses r ON r.id = a.response_id WHERE r.survey_id = ?",
    )
    .bind(id)
    .fetch_all(&state.db)
    .await?;
    let mut headers: Vec<&str> = vec!["Nama"];
    headers.extend(qs.iter().map(|q| q.prompt.as_str()));
    let rows: Vec<Vec<crate::xlsx::Cell>> = responses
        .iter()
        .map(|(r, name)| {
            let mut row = vec![T(name.clone().unwrap_or_default())];
            for q in &qs {
                let v = answers
                    .iter()
                    .find(|a| a.0 == *r && a.1 == q.id)
                    .map(|a| a.2.clone())
                    .unwrap_or_default();
                row.push(T(v));
            }
            row
        })
        .collect();
    let bytes = crate::xlsx::build("Survei", &headers, &rows)?;
    Ok(crate::xlsx::response(bytes, &format!("survei-{id}.xlsx")))
}
