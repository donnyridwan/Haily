//! JSON API mounted at `/api/v1`.

pub mod account;
pub mod app;
pub mod assets;
pub mod attendance;
pub mod employees;
pub mod holidays;
pub mod info;
pub mod payroll;
pub mod policies;
pub mod public;
pub mod requests;
pub mod schedule;
pub mod settings;
pub mod setup;
pub mod surveys;
pub mod system;

use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use serde::Serialize;
use sqlx::SqlitePool;

use crate::AppState;
use crate::error::{ApiError, ApiResult};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/health", get(health))
        .merge(public::router())
        .merge(setup::router())
        .merge(account::router())
        .merge(employees::router())
        .merge(assets::router())
        .merge(settings::router())
        .merge(holidays::router())
        .merge(schedule::router())
        .merge(attendance::router())
        .merge(requests::router())
        .merge(payroll::router())
        .merge(info::router())
        .merge(policies::router())
        .merge(surveys::router())
        .merge(system::router())
        .merge(app::router())
        .fallback(not_found)
}

#[derive(Debug, Serialize)]
pub struct Health {
    pub status: &'static str,
    pub version: &'static str,
}

/// Liveness + database check. Used by the Docker healthcheck and the APK.
async fn health(State(state): State<AppState>) -> Result<Json<Health>, ApiError> {
    sqlx::query("SELECT 1").execute(&state.db).await?;
    Ok(Json(Health {
        status: "ok",
        version: crate::VERSION,
    }))
}

pub async fn not_found() -> ApiError {
    ApiError::not_found()
}

/// The single business row (exists once setup has started).
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Business {
    pub name: String,
    #[serde(skip)]
    pub logo_path: Option<String>,
    pub timezone: String,
    pub locale: String,
    pub grace_minutes: i64,
    pub gps_accuracy_m: i64,
    pub require_selfie: bool,
    pub validate_location: bool,
    pub photo_retention_days: i64,
    pub default_leave_days: i64,
    pub update_check: bool,
    pub step_location: i64,
    pub step_hours: i64,
    pub step_leave: i64,
    pub step_employees: i64,
    #[serde(skip)]
    pub created_at: String,
}

impl Business {
    /// First day attendance is tracked (the day setup ran): earlier days are never "absent".
    pub fn since(&self) -> Option<time::Date> {
        crate::timeutil::parse_ts(&self.created_at)
            .map(|t| crate::timeutil::local_date(t, &self.timezone))
    }
}

pub async fn business(db: &SqlitePool) -> ApiResult<Business> {
    sqlx::query_as::<_, Business>(
        "SELECT name, logo_path, timezone, locale, grace_minutes, gps_accuracy_m, require_selfie,
                validate_location, photo_retention_days, default_leave_days, update_check,
                step_location, step_hours, step_leave, step_employees, created_at
         FROM business WHERE id = 1",
    )
    .fetch_optional(db)
    .await?
    .ok_or(ApiError::conflict("setup.required"))
}

pub fn ok() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "ok": true }))
}

pub fn bool_i(b: bool) -> i64 {
    i64::from(b)
}
