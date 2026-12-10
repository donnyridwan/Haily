//! HAILY server library: configuration, database, HTTP API and the embedded SPA.

pub mod api;
pub mod config;
pub mod db;
pub mod error;
pub mod spa;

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
}

/// Content Security Policy for the SPA. Everything is served from this origin;
/// `blob:`/`data:` images are needed for the selfie preview. Inline scripts are
/// allowed only by hash (SvelteKit's bootstrap in `index.html`).
pub fn content_security_policy(script_hashes: &[String]) -> String {
    let mut script_src = String::from("'self'");
    for h in script_hashes {
        script_src.push(' ');
        script_src.push_str(h);
    }
    format!(
        "default-src 'self'; img-src 'self' blob: data:; media-src 'self' blob:; \
         style-src 'self' 'unsafe-inline'; script-src {script_src}; connect-src 'self'; \
         font-src 'self'; object-src 'none'; base-uri 'self'; frame-ancestors 'none'; \
         form-action 'self'"
    )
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
        .nest("/api/v1", api::router())
        .route("/api", axum::routing::any(api::not_found))
        .route("/api/{*rest}", axum::routing::any(api::not_found))
        .fallback(spa::serve)
        .with_state(state);

    for (name, value) in headers {
        router = router.layer(SetResponseHeaderLayer::if_not_present(name, value));
    }
    router.layer(tower_http::trace::TraceLayer::new_for_http())
}
