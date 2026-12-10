use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use haily::{AppState, db};
use http_body_util::BodyExt;
use tower::ServiceExt;

async fn app() -> axum::Router {
    let pool = db::connect_memory().await.unwrap();
    db::MIGRATOR.run(&pool).await.unwrap();
    let dir = tempfile::tempdir().unwrap().keep();
    haily::app(AppState::new(pool, dir, haily::clock::Clock::system()))
}

async fn get(path: &str) -> (StatusCode, axum::http::HeaderMap, Vec<u8>) {
    let res = app()
        .await
        .oneshot(Request::get(path).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let headers = res.headers().clone();
    let body = res.into_body().collect().await.unwrap().to_bytes().to_vec();
    (status, headers, body)
}

#[tokio::test]
async fn health_reports_ok_and_version() {
    let (status, _, body) = get("/api/v1/health").await;
    assert_eq!(status, StatusCode::OK);
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["status"], "ok");
    assert_eq!(json["version"], haily::VERSION);
}

#[tokio::test]
async fn unknown_api_route_returns_error_code_not_sentence() {
    for path in ["/api/v1/nope", "/api/v2/health", "/api"] {
        let (status, headers, body) = get(path).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{path}");
        assert!(
            headers[header::CONTENT_TYPE]
                .to_str()
                .unwrap()
                .starts_with("application/json")
        );
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(
            json,
            serde_json::json!({ "error": { "code": "common.not_found" } })
        );
    }
}

#[tokio::test]
async fn client_routes_get_the_spa_shell() {
    for path in ["/", "/karyawan", "/settings/backup"] {
        let (status, headers, _) = get(path).await;
        assert_eq!(status, StatusCode::OK, "{path}");
        assert!(
            headers[header::CONTENT_TYPE]
                .to_str()
                .unwrap()
                .starts_with("text/html")
        );
        assert_eq!(headers[header::CACHE_CONTROL], "no-cache");
    }
}

#[tokio::test]
async fn missing_static_file_is_404() {
    let (status, _, _) = get("/_app/immutable/missing-file.js").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn security_headers_are_set() {
    let (_, headers, _) = get("/").await;
    assert_eq!(headers["x-content-type-options"], "nosniff");
    assert_eq!(headers["x-frame-options"], "DENY");
    assert!(
        headers["content-security-policy"]
            .to_str()
            .unwrap()
            .contains("default-src 'self'")
    );
    assert!(
        headers["permissions-policy"]
            .to_str()
            .unwrap()
            .contains("camera=(self)")
    );
}

#[tokio::test]
async fn app_cors_preflight_allows_the_android_origin_only() {
    let preflight = |origin: &'static str| {
        Request::builder()
            .method("OPTIONS")
            .uri("/api/v1/me/today")
            .header(header::ORIGIN, origin)
            .header(header::ACCESS_CONTROL_REQUEST_METHOD, "POST")
            .header(header::ACCESS_CONTROL_REQUEST_HEADERS, "authorization")
            .body(Body::empty())
            .unwrap()
    };
    let res = app()
        .await
        .oneshot(preflight("https://localhost"))
        .await
        .unwrap();
    assert_eq!(
        res.headers()[header::ACCESS_CONTROL_ALLOW_ORIGIN],
        "https://localhost"
    );
    let res = app()
        .await
        .oneshot(preflight("https://evil.example"))
        .await
        .unwrap();
    assert!(
        res.headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .is_none()
    );
}

#[tokio::test]
async fn qr_code_is_svg_and_apk_is_missing_without_a_file() {
    let (status, headers, body) = get("/api/v1/qr.svg?text=https%3A%2F%2Fx.id%2Fi%2Fabc").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers[header::CONTENT_TYPE], "image/svg+xml");
    assert!(String::from_utf8_lossy(&body).contains("<svg"));
    let (status, _, _) = get("/api/v1/qr.svg?text=").await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _, _) = get("/download/haily.apk").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
