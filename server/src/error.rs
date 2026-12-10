//! API errors. The server returns stable error codes, never sentences: the web
//! app translates the code with its i18n files.

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiError {
    pub status: StatusCode,
    /// Dotted error code, e.g. `common.not_found` or `attendance.camera_required`.
    pub code: &'static str,
    /// Form field the error belongs to, if any.
    pub field: Option<&'static str>,
}

pub type ApiResult<T> = Result<T, ApiError>;

impl ApiError {
    pub const fn new(status: StatusCode, code: &'static str) -> Self {
        Self {
            status,
            code,
            field: None,
        }
    }
    pub const fn not_found() -> Self {
        Self::new(StatusCode::NOT_FOUND, "common.not_found")
    }
    pub const fn internal() -> Self {
        Self::new(StatusCode::INTERNAL_SERVER_ERROR, "common.internal")
    }
    pub const fn bad_request(code: &'static str) -> Self {
        Self::new(StatusCode::BAD_REQUEST, code)
    }
    pub const fn conflict(code: &'static str) -> Self {
        Self::new(StatusCode::CONFLICT, code)
    }
    pub const fn unauthorized() -> Self {
        Self::new(StatusCode::UNAUTHORIZED, "auth.required")
    }
    pub const fn forbidden() -> Self {
        Self::new(StatusCode::FORBIDDEN, "auth.forbidden")
    }
    /// 422 with the field that failed, e.g. `validation("name", "validation.required")`.
    pub const fn validation(field: &'static str, code: &'static str) -> Self {
        Self {
            status: StatusCode::UNPROCESSABLE_ENTITY,
            code,
            field: Some(field),
        }
    }
    pub const fn required(field: &'static str) -> Self {
        Self::validation(field, "validation.required")
    }
    pub const fn invalid(field: &'static str) -> Self {
        Self::validation(field, "validation.invalid")
    }
}

#[derive(Serialize)]
struct Body<'a> {
    error: Inner<'a>,
}

#[derive(Serialize)]
struct Inner<'a> {
    code: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    field: Option<&'a str>,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (
            self.status,
            Json(Body {
                error: Inner {
                    code: self.code,
                    field: self.field,
                },
            }),
        )
            .into_response()
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(err: sqlx::Error) -> Self {
        if let sqlx::Error::Database(db) = &err
            && db.is_unique_violation()
        {
            return Self::conflict("common.duplicate");
        }
        tracing::error!(error = %err, "database error");
        Self::internal()
    }
}

impl From<std::io::Error> for ApiError {
    fn from(err: std::io::Error) -> Self {
        tracing::error!(error = %err, "io error");
        Self::internal()
    }
}
