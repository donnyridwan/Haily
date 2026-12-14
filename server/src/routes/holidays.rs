//! Public holidays: built-in national list plus the business's own days off.

use axum::extract::{Path, Query, State};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::AppState;
use crate::activity;
use crate::auth::{AdminUser, CurrentUser};
use crate::error::{ApiError, ApiResult};
use crate::extract::{JsonBody, nullable, required_text};
use crate::routes::{business, ok};
use crate::timeutil::{fmt_date, fmt_ts, local_date, parse_date};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/holidays", get(list))
        .route("/settings/holidays", post(create))
        .route("/settings/holidays/fill", post(fill))
        .route("/settings/holidays/{id}", patch(update).delete(remove))
}

#[derive(Serialize, sqlx::FromRow)]
struct Holiday {
    id: i64,
    date: String,
    name: String,
    kind: String,
    location_id: Option<i64>,
    location_name: Option<String>,
    observed: bool,
}

#[derive(Deserialize, Default)]
struct ListQuery {
    year: Option<i32>,
}

async fn list(
    State(state): State<AppState>,
    _user: CurrentUser,
    Query(q): Query<ListQuery>,
) -> ApiResult<Json<Vec<Holiday>>> {
    let year = match q.year {
        Some(y) => y,
        None => local_date(state.clock.now(), &business(&state.db).await?.timezone).year(),
    };
    Ok(Json(
        sqlx::query_as(
            "SELECT h.id, h.date, h.name, h.kind, h.location_id, l.name AS location_name, h.observed
             FROM holidays h LEFT JOIN locations l ON l.id = h.location_id
             WHERE h.date BETWEEN ? AND ? ORDER BY h.date, h.id",
        )
        .bind(format!("{year:04}-01-01"))
        .bind(format!("{year:04}-12-31"))
        .fetch_all(&state.db)
        .await?,
    ))
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct HolidayBody {
    date: Option<String>,
    name: Option<String>,
    #[serde(deserialize_with = "nullable")]
    location_id: Option<Option<i64>>,
    observed: Option<bool>,
}

fn check_date(v: &str) -> ApiResult<String> {
    parse_date(v).map(fmt_date).ok_or(ApiError::invalid("date"))
}

async fn check_location(state: &AppState, id: Option<i64>) -> ApiResult<()> {
    if let Some(id) = id {
        let found: Option<i64> =
            sqlx::query_scalar("SELECT id FROM locations WHERE id = ? AND active = 1")
                .bind(id)
                .fetch_optional(&state.db)
                .await?;
        found.ok_or(ApiError::invalid("location_id"))?;
    }
    Ok(())
}

fn duplicate(e: sqlx::Error) -> ApiError {
    match &e {
        sqlx::Error::Database(d) if d.is_unique_violation() => ApiError::conflict("holiday.exists"),
        _ => e.into(),
    }
}

async fn create(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    JsonBody(b): JsonBody<HolidayBody>,
) -> ApiResult<Json<Value>> {
    let date = check_date(b.date.as_deref().unwrap_or(""))?;
    let name = required_text(b.name.as_deref().unwrap_or(""), "name", 100)?;
    let location = b.location_id.flatten();
    check_location(&state, location).await?;
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO holidays (date, name, kind, location_id, observed, created_at) VALUES (?, ?, 'business', ?, 1, ?) RETURNING id",
    )
    .bind(&date)
    .bind(&name)
    .bind(location)
    .bind(fmt_ts(now))
    .fetch_one(&mut *tx)
    .await
    .map_err(duplicate)?;
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "holiday.created",
        Some(("holiday", id)),
        json!({ "date": date, "name": name, "location_id": location }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "id": id })))
}

async fn update(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<i64>,
    JsonBody(b): JsonBody<HolidayBody>,
) -> ApiResult<Json<Value>> {
    let (date, name, location, observed): (String, String, Option<i64>, bool) =
        sqlx::query_as("SELECT date, name, location_id, observed FROM holidays WHERE id = ?")
            .bind(id)
            .fetch_optional(&state.db)
            .await?
            .ok_or_else(ApiError::not_found)?;
    let date = match b.date.as_deref() {
        Some(d) => check_date(d)?,
        None => date,
    };
    let name = match b.name.as_deref() {
        Some(n) => required_text(n, "name", 100)?,
        None => name,
    };
    let location = b.location_id.unwrap_or(location);
    check_location(&state, location).await?;
    let observed = b.observed.unwrap_or(observed);
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    sqlx::query(
        "UPDATE holidays SET date = ?, name = ?, location_id = ?, observed = ? WHERE id = ?",
    )
    .bind(&date)
    .bind(&name)
    .bind(location)
    .bind(observed)
    .bind(id)
    .execute(&mut *tx)
    .await
    .map_err(duplicate)?;
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "holiday.updated",
        Some(("holiday", id)),
        json!({ "date": date, "name": name, "location_id": location, "observed": observed }),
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
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    let row: Option<(String, String)> =
        sqlx::query_as("DELETE FROM holidays WHERE id = ? RETURNING date, name")
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?;
    let (date, name) = row.ok_or_else(ApiError::not_found)?;
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "holiday.deleted",
        Some(("holiday", id)),
        json!({ "date": date, "name": name }),
    )
    .await?;
    tx.commit().await?;
    Ok(ok())
}

#[derive(Deserialize)]
struct FillBody {
    year: i32,
}

/// Add the built-in national holidays and collective leave for a year; rows
/// that already exist (same date and name) are left alone.
async fn fill(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    JsonBody(b): JsonBody<FillBody>,
) -> ApiResult<Json<Value>> {
    let list = crate::holidays::builtin(b.year);
    if list.is_empty() {
        return Err(ApiError::conflict("holidays.unknown_year"));
    }
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    let mut added = 0u64;
    for (date, name, kind) in list {
        added += sqlx::query(
            "INSERT INTO holidays (date, name, kind, location_id, observed, created_at) VALUES (?, ?, ?, NULL, ?, ?)
             ON CONFLICT DO NOTHING",
        )
        .bind(date)
        .bind(name)
        .bind(kind)
        // Collective leave is optional for private businesses: off until the admin turns it on.
        .bind(*kind == "national")
        .bind(fmt_ts(now))
        .execute(&mut *tx)
        .await?
        .rows_affected();
    }
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "holiday.filled",
        None,
        json!({ "year": b.year, "added": added }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "added": added })))
}
