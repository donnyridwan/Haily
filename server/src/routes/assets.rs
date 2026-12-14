//! Asset records: what an employee holds (uniform, keys, phone). Records only:
//! no stock, prices or depreciation.

use axum::extract::{Path, State};
use axum::routing::{get, patch};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::AppState;
use crate::activity;
use crate::auth::{AdminUser, EmployeeUser};
use crate::error::{ApiError, ApiResult};
use crate::extract::{JsonBody, nullable, optional_text, required_text};
use crate::routes::ok;
use crate::timeutil::{fmt_date, fmt_ts, parse_date};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/employees/{id}/assets", get(list).post(create))
        .route("/assets/{id}", patch(update).delete(remove))
        .route("/assets/outstanding", get(outstanding))
        .route("/me/assets", get(mine))
}

#[derive(Serialize, sqlx::FromRow)]
struct Asset {
    id: i64,
    employee_id: i64,
    name: String,
    note: String,
    handed_on: String,
    returned_on: Option<String>,
}

const SELECT: &str =
    "SELECT id, employee_id, name, note, handed_on, returned_on FROM assets WHERE employee_id = ?
     ORDER BY returned_on IS NOT NULL, handed_on DESC, id DESC";

async fn of(state: &AppState, employee_id: i64) -> ApiResult<Vec<Asset>> {
    Ok(sqlx::query_as(SELECT)
        .bind(employee_id)
        .fetch_all(&state.db)
        .await?)
}

async fn list(
    State(state): State<AppState>,
    AdminUser(_): AdminUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<Vec<Asset>>> {
    Ok(Json(of(&state, id).await?))
}

async fn mine(State(state): State<AppState>, emp: EmployeeUser) -> ApiResult<Json<Vec<Asset>>> {
    Ok(Json(of(&state, emp.employee_id).await?))
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct AssetBody {
    name: Option<String>,
    note: Option<String>,
    handed_on: Option<String>,
    #[serde(deserialize_with = "nullable")]
    returned_on: Option<Option<String>>,
}

fn date(v: &str, field: &'static str) -> ApiResult<String> {
    parse_date(v).map(fmt_date).ok_or(ApiError::invalid(field))
}

async fn create(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<i64>,
    JsonBody(b): JsonBody<AssetBody>,
) -> ApiResult<Json<Value>> {
    let name = required_text(b.name.as_deref().unwrap_or(""), "name", 100)?;
    let note = optional_text(b.note.as_deref(), "note", 200)?.unwrap_or_default();
    let handed = date(b.handed_on.as_deref().unwrap_or(""), "handed_on")?;
    let exists: Option<i64> = sqlx::query_scalar("SELECT id FROM employees WHERE id = ?")
        .bind(id)
        .fetch_optional(&state.db)
        .await?;
    exists.ok_or_else(ApiError::not_found)?;
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    let asset: i64 = sqlx::query_scalar(
        "INSERT INTO assets (employee_id, name, note, handed_on, created_by, created_at) VALUES (?, ?, ?, ?, ?, ?) RETURNING id",
    )
    .bind(id)
    .bind(&name)
    .bind(&note)
    .bind(&handed)
    .bind(admin.id)
    .bind(fmt_ts(now))
    .fetch_one(&mut *tx)
    .await?;
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "asset.created",
        Some(("employee", id)),
        json!({ "asset_id": asset, "name": name, "handed_on": handed }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "id": asset })))
}

async fn update(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<i64>,
    JsonBody(b): JsonBody<AssetBody>,
) -> ApiResult<Json<Value>> {
    let a: Asset = sqlx::query_as(
        "SELECT id, employee_id, name, note, handed_on, returned_on FROM assets WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(ApiError::not_found)?;
    let name = match b.name.as_deref() {
        Some(n) => required_text(n, "name", 100)?,
        None => a.name,
    };
    let note = match b.note.as_deref() {
        Some(n) => optional_text(Some(n), "note", 200)?.unwrap_or_default(),
        None => a.note,
    };
    let handed = match b.handed_on.as_deref() {
        Some(d) => date(d, "handed_on")?,
        None => a.handed_on,
    };
    let returned = match b.returned_on {
        Some(Some(d)) => Some(date(&d, "returned_on")?),
        Some(None) => None,
        None => a.returned_on,
    };
    if returned.as_deref().is_some_and(|r| r < handed.as_str()) {
        return Err(ApiError::validation(
            "returned_on",
            "asset.returned_before_handed",
        ));
    }
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    sqlx::query(
        "UPDATE assets SET name = ?, note = ?, handed_on = ?, returned_on = ? WHERE id = ?",
    )
    .bind(&name)
    .bind(&note)
    .bind(&handed)
    .bind(&returned)
    .bind(id)
    .execute(&mut *tx)
    .await?;
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "asset.updated",
        Some(("employee", a.employee_id)),
        json!({ "asset_id": id, "name": name, "returned_on": returned }),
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
    let row: Option<(i64, String)> =
        sqlx::query_as("DELETE FROM assets WHERE id = ? RETURNING employee_id, name")
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?;
    let (emp, name) = row.ok_or_else(ApiError::not_found)?;
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "asset.deleted",
        Some(("employee", emp)),
        json!({ "asset_id": id, "name": name }),
    )
    .await?;
    tx.commit().await?;
    Ok(ok())
}

#[derive(Serialize, sqlx::FromRow)]
struct Outstanding {
    asset_id: i64,
    name: String,
    employee_id: i64,
    employee_name: String,
    exit_date: Option<String>,
}

/// Items not handed back by people who are leaving or have left (Home reminder).
async fn outstanding(
    State(state): State<AppState>,
    AdminUser(_): AdminUser,
) -> ApiResult<Json<Vec<Outstanding>>> {
    Ok(Json(
        sqlx::query_as(
            "SELECT a.id AS asset_id, a.name, e.id AS employee_id, u.name AS employee_name,
                    coalesce(e.exit_date, e.deactivated_at) AS exit_date
             FROM assets a JOIN employees e ON e.id = a.employee_id JOIN users u ON u.id = e.user_id
             WHERE a.returned_on IS NULL AND (e.exit_date IS NOT NULL OR e.active = 0)
             ORDER BY exit_date, u.name, a.id",
        )
        .fetch_all(&state.db)
        .await?,
    ))
}
