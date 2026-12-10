//! Endpoints that work before signing in: business name/logo for the login
//! screen, and whether setup is still needed.

use axum::extract::State;
use axum::response::Response;
use axum::routing::get;
use axum::{Json, Router};
use serde::Serialize;

use crate::AppState;
use crate::error::{ApiError, ApiResult};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/public/info", get(info))
        .route("/public/logo", get(logo))
}

#[derive(Serialize)]
pub struct PublicInfo {
    pub needs_setup: bool,
    pub name: Option<String>,
    pub logo_url: Option<String>,
    pub locale: String,
    pub version: &'static str,
}

pub fn logo_url(path: Option<&str>) -> Option<String> {
    path.map(|p| {
        let v: String = p.chars().rev().take(8).collect();
        format!("/api/v1/public/logo?v={v}")
    })
}

async fn info(State(state): State<AppState>) -> ApiResult<Json<PublicInfo>> {
    let users: i64 = sqlx::query_scalar("SELECT count(*) FROM users")
        .fetch_one(&state.db)
        .await?;
    let biz: Option<(String, Option<String>, String)> =
        sqlx::query_as("SELECT name, logo_path, locale FROM business WHERE id = 1")
            .fetch_optional(&state.db)
            .await?;
    Ok(Json(PublicInfo {
        needs_setup: users == 0,
        name: biz.as_ref().map(|b| b.0.clone()),
        logo_url: biz.as_ref().and_then(|b| logo_url(b.1.as_deref())),
        locale: biz.map(|b| b.2).unwrap_or_else(|| "id".into()),
        version: crate::VERSION,
    }))
}

async fn logo(State(state): State<AppState>) -> ApiResult<Response> {
    let path: Option<String> = sqlx::query_scalar("SELECT logo_path FROM business WHERE id = 1")
        .fetch_optional(&state.db)
        .await?
        .flatten();
    let path = path.ok_or_else(ApiError::not_found)?;
    crate::files::serve(&state.files_dir(), &path, None).await
}
