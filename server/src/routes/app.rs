//! Android app support: the live-update manifest and web bundle, the APK file,
//! and QR codes for invite links.
//!
//! The APK ships a copy of the web app; on start it asks its business server for
//! `/app/manifest` and, when the version differs, downloads `/app/bundle.zip` so
//! the screens on the phone always match the server version.

use std::io::Write;
use std::sync::OnceLock;

use axum::Json;
use axum::Router;
use axum::extract::{Query, State};
use axum::http::{HeaderValue, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::AppState;
use crate::error::{ApiError, ApiResult};
use crate::spa;

/// Oldest APK build (Android `versionCode`) that still works with this server.
/// Raise it when the web app starts needing a native change (new plugin, permission).
pub const MIN_APK_VERSION: u32 = 1;

/// Where the Docker image puts the APK. A file at `<data>/haily.apk` takes precedence.
const IMAGE_APK: &str = "/usr/local/share/haily/haily.apk";

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/app/manifest", get(manifest))
        .route("/app/bundle.zip", get(bundle_zip))
        .route("/qr.svg", get(qr))
}

struct Bundle {
    bytes: Vec<u8>,
    sha256: String,
    version: String,
}

static BUNDLE: OnceLock<Option<Bundle>> = OnceLock::new();

/// The web app zipped once per process. shortcut: in debug builds a rebuilt web app
/// is only picked up after a server restart, fine for development.
fn bundle() -> Option<&'static Bundle> {
    BUNDLE
        .get_or_init(|| build_bundle(&spa::embedded_files()))
        .as_ref()
}

/// Deterministic zip (sorted names, fixed timestamps) so the hash only changes with the content.
fn build_bundle(files: &[(String, Vec<u8>)]) -> Option<Bundle> {
    if !files.iter().any(|(n, _)| n == "index.html") {
        return None;
    }
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .last_modified_time(zip::DateTime::default());
    for (name, data) in files {
        zip.start_file(name.as_str(), opts).ok()?;
        zip.write_all(data).ok()?;
    }
    let bytes = zip.finish().ok()?.into_inner();
    let sha256 = format!("{:x}", Sha256::digest(&bytes));
    let version = format!("{}-{}", crate::VERSION, &sha256[..8]);
    Some(Bundle {
        bytes,
        sha256,
        version,
    })
}

#[derive(Serialize)]
struct Manifest {
    version: String,
    sha256: String,
    min_apk_version: u32,
    bundle_url: &'static str,
    /// Present when this server has an APK to hand out.
    apk_url: Option<&'static str>,
}

async fn manifest(State(state): State<AppState>) -> ApiResult<Json<Manifest>> {
    let b = bundle().ok_or_else(ApiError::not_found)?;
    Ok(Json(Manifest {
        version: b.version.clone(),
        sha256: b.sha256.clone(),
        min_apk_version: MIN_APK_VERSION,
        bundle_url: "/api/v1/app/bundle.zip",
        apk_url: apk_path(&state).map(|_| "/download/haily.apk"),
    }))
}

async fn bundle_zip() -> ApiResult<Response> {
    let b = bundle().ok_or_else(ApiError::not_found)?;
    Ok((
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static("application/zip"),
            ),
            (header::CACHE_CONTROL, HeaderValue::from_static("no-cache")),
        ],
        b.bytes.clone(),
    )
        .into_response())
}

fn apk_path(state: &AppState) -> Option<std::path::PathBuf> {
    let own = state.data_dir.join("haily.apk");
    if own.is_file() {
        return Some(own);
    }
    let image = std::path::PathBuf::from(IMAGE_APK);
    image.is_file().then_some(image)
}

/// `GET /download/haily.apk` (outside the API so the link is short and readable).
pub async fn apk(State(state): State<AppState>) -> ApiResult<Response> {
    let path = apk_path(&state).ok_or_else(ApiError::not_found)?;
    let bytes = tokio::fs::read(path)
        .await
        .map_err(|_| ApiError::not_found())?;
    Ok((
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static("application/vnd.android.package-archive"),
            ),
            (
                header::CONTENT_DISPOSITION,
                HeaderValue::from_static("attachment; filename=\"haily.apk\""),
            ),
        ],
        bytes,
    )
        .into_response())
}

#[derive(Deserialize)]
struct QrQuery {
    text: String,
}

/// QR code as SVG, drawn with `currentColor` so it follows the theme.
async fn qr(Query(q): Query<QrQuery>) -> ApiResult<Response> {
    if q.text.is_empty() || q.text.len() > 512 {
        return Err(ApiError::invalid("text"));
    }
    let code = qrcode::QrCode::new(q.text.as_bytes()).map_err(|_| ApiError::invalid("text"))?;
    let svg = code
        .render::<qrcode::render::svg::Color>()
        .min_dimensions(200, 200)
        .dark_color(qrcode::render::svg::Color("currentColor"))
        .light_color(qrcode::render::svg::Color("transparent"))
        .build();
    Ok((
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static("image/svg+xml"),
            ),
            (
                header::CACHE_CONTROL,
                HeaderValue::from_static("private, max-age=3600"),
            ),
        ],
        svg,
    )
        .into_response())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundle_needs_index_and_is_deterministic() {
        assert!(build_bundle(&[("a.js".into(), b"x".to_vec())]).is_none());
        let files = vec![
            ("index.html".to_string(), b"<html>".to_vec()),
            ("_app/a.js".to_string(), b"console.log(1)".to_vec()),
        ];
        let a = build_bundle(&files).unwrap();
        let b = build_bundle(&files).unwrap();
        assert_eq!(a.sha256, b.sha256);
        assert!(a.version.starts_with(crate::VERSION));
        let changed = build_bundle(&[("index.html".to_string(), b"<html>2".to_vec())]).unwrap();
        assert_ne!(a.sha256, changed.sha256);
    }
}
