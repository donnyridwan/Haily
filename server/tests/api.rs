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
