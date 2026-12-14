//! HAILY server library: configuration, database, HTTP API and the embedded SPA.

pub mod activity;
pub mod auth;
pub mod clock;
pub mod config;
pub mod db;
pub mod error;
pub mod extract;
pub mod files;
pub mod holidays;
pub mod pdf;
pub mod restore;
pub mod routes;
pub mod rules;
pub mod spa;
pub mod tasks;
pub mod timeutil;
pub mod xlsx;

use std::path::PathBuf;
use std::sync::Arc;

use axum::Router;
use axum::http::{HeaderName, HeaderValue, header};
use sqlx::SqlitePool;
use tower_http::set_header::SetResponseHeaderLayer;

/// Application version, shown by `/api/v1/health` and compared with the mobile bundle.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Shared state handed to every request handler.
#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
    /// Holds `haily.db`, `photos/`, `files/`, `backups/`.
    pub data_dir: PathBuf,
    pub clock: clock::Clock,
    pub limiter: Arc<auth::RateLimiter>,
}

impl AppState {
    pub fn new(db: SqlitePool, data_dir: PathBuf, clock: clock::Clock) -> Self {
        Self {
            db,
            data_dir,
            clock,
            limiter: Arc::new(auth::RateLimiter::default()),
        }
    }

    pub fn files_dir(&self) -> PathBuf {
        self.data_dir.join("files")
    }

    pub fn photos_dir(&self) -> PathBuf {
        self.data_dir.join("photos")
    }

    pub fn backups_dir(&self) -> PathBuf {
        self.data_dir.join("backups")
    }
}

/// Content Security Policy for the SPA. Everything is served from this origin;
/// `blob:`/`data:` images are needed for the selfie preview; OpenStreetMap tiles
/// show location points on a map; the update check reads GitHub releases. Inline scripts are
/// allowed only by hash (SvelteKit's bootstrap in `index.html`).
pub fn content_security_policy(script_hashes: &[String]) -> String {
    let mut script_src = String::from("'self'");
    for h in script_hashes {
        script_src.push(' ');
        script_src.push_str(h);
    }
    format!(
        "default-src 'self'; img-src 'self' blob: data: https://tile.openstreetmap.org; media-src 'self' blob:; \
         style-src 'self' 'unsafe-inline'; script-src {script_src}; connect-src 'self' https://api.github.com; \
         font-src 'self'; object-src 'none'; base-uri 'self'; frame-ancestors 'none'; \
         form-action 'self'"
    )
}

/// The Android app runs the web bundle from `https://localhost` and calls the
/// business server with a Bearer token, so the API answers that origin only.
fn app_cors() -> tower_http::cors::CorsLayer {
    use tower_http::cors::{AllowOrigin, Any, CorsLayer};
    CorsLayer::new()
        .allow_origin(AllowOrigin::list([
            HeaderValue::from_static("https://localhost"),
            HeaderValue::from_static("http://localhost"),
            HeaderValue::from_static("capacitor://localhost"),
        ]))
        .allow_methods(Any)
        .allow_headers([
            header::AUTHORIZATION,
            header::CONTENT_TYPE,
            header::ACCEPT,
            HeaderName::from_static(auth::CSRF_HEADER),
        ])
        .max_age(std::time::Duration::from_secs(3600))
}

/// Build the full HTTP application: API under `/api/v1`, SPA for everything else.
pub fn app(state: AppState) -> Router {
    let csp = content_security_policy(&spa::inline_script_hashes());
    let headers: [(HeaderName, HeaderValue); 5] = [
        (
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ),
        (header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY")),
        (
            header::REFERRER_POLICY,
            HeaderValue::from_static("same-origin"),
        ),
        (
            header::CONTENT_SECURITY_POLICY,
            HeaderValue::from_str(&csp).expect("CSP is a valid header value"),
        ),
        (
            HeaderName::from_static("permissions-policy"),
            HeaderValue::from_static("camera=(self), geolocation=(self), microphone=()"),
        ),
    ];

    let mut router = Router::new()
        .nest("/api/v1", routes::router().layer(app_cors()))
        .route("/download/haily.apk", axum::routing::get(routes::app::apk))
        .route("/api", axum::routing::any(routes::not_found))
        .route("/api/{*rest}", axum::routing::any(routes::not_found))
        .fallback(spa::serve)
        .with_state(state);

    for (name, value) in headers {
        router = router.layer(SetResponseHeaderLayer::if_not_present(name, value));
    }
    router
        .layer(axum::extract::DefaultBodyLimit::max(12 * 1024 * 1024))
        .layer(tower_http::trace::TraceLayer::new_for_http())
}
