//! Request extractors that turn rejections into error codes.

use axum::extract::{FromRequest, Request};
use serde::Deserialize as _;
use serde::de::DeserializeOwned;

use crate::error::ApiError;

/// Like `axum::Json`, but a malformed body becomes `common.bad_request`.
pub struct JsonBody<T>(pub T);

impl<S, T> FromRequest<S> for JsonBody<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        match axum::Json::<T>::from_request(req, state).await {
            Ok(axum::Json(v)) => Ok(Self(v)),
            Err(e) => {
                tracing::debug!(error = %e, "bad json body");
                Err(ApiError::bad_request("common.bad_request"))
            }
        }
    }
}

/// Trim a required text field; empty means "required".
pub fn required_text(value: &str, field: &'static str, max: usize) -> Result<String, ApiError> {
    let v = value.trim();
    if v.is_empty() {
        return Err(ApiError::required(field));
    }
    if v.chars().count() > max {
        return Err(ApiError::validation(field, "validation.too_long"));
    }
    Ok(v.to_string())
}

/// Trim an optional text field; empty becomes `None`.
pub fn optional_text(
    value: Option<&str>,
    field: &'static str,
    max: usize,
) -> Result<Option<String>, ApiError> {
    match value.map(str::trim) {
        None | Some("") => Ok(None),
        Some(v) if v.chars().count() > max => {
            Err(ApiError::validation(field, "validation.too_long"))
        }
        Some(v) => Ok(Some(v.to_string())),
    }
}

/// For PATCH fields where JSON `null` means "clear": absent → `None`, `null` → `Some(None)`.
/// Use with `#[serde(default, deserialize_with = "crate::extract::nullable")]`.
pub fn nullable<'de, D, T>(d: D) -> Result<Option<Option<T>>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::Deserialize<'de>,
{
    Option::<T>::deserialize(d).map(Some)
}
