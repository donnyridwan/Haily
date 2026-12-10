//! Test harness: an in-memory app with a manual clock and a small HTTP client.
#![allow(dead_code)]

use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use haily::clock::Clock;
use haily::{AppState, db};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use time::OffsetDateTime;
use time::macros::datetime;
use tower::ServiceExt;

pub struct TestApp {
    pub router: axum::Router,
    pub state: AppState,
    pub clock: Clock,
    _dir: tempfile::TempDir,
}

/// Monday 2026-12-07 08:00 WIB.
pub const START: OffsetDateTime = datetime!(2026-12-07 01:00 UTC);

pub struct Res {
    pub status: StatusCode,
    pub headers: axum::http::HeaderMap,
    pub body: Vec<u8>,
}

impl Res {
    pub fn json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap_or(Value::Null)
    }
    pub fn code(&self) -> String {
        self.json()["error"]["code"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    }
}

#[derive(Clone, Default)]
pub struct Auth {
    pub cookie: Option<String>,
    pub bearer: Option<String>,
    pub csrf: bool,
}

impl TestApp {
    pub async fn new() -> Self {
        // A real file: VACUUM INTO (backups) does not work with sqlx's in-memory URI.
        let dir = tempfile::tempdir().unwrap();
        let pool = db::connect(&dir.path().join("haily.db")).await.unwrap();
        db::MIGRATOR.run(&pool).await.unwrap();
        let clock = Clock::manual(START);
        let state = AppState::new(pool, dir.path().to_path_buf(), clock.clone());
        Self {
            router: haily::app(state.clone()),
            state,
            clock,
            _dir: dir,
        }
    }

    pub async fn raw(&self, req: Request<Body>) -> Res {
        let res = self.router.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let headers = res.headers().clone();
        let body = res.into_body().collect().await.unwrap().to_bytes().to_vec();
        Res {
            status,
            headers,
            body,
        }
    }

    pub async fn call(&self, auth: &Auth, method: Method, path: &str, body: Option<Value>) -> Res {
        let mut b = Request::builder()
            .method(method)
            .uri(format!("/api/v1{path}"));
        if let Some(c) = &auth.cookie {
            b = b.header(header::COOKIE, format!("haily_session={c}"));
        }
        if let Some(t) = &auth.bearer {
            b = b.header(header::AUTHORIZATION, format!("Bearer {t}"));
        }
        if auth.csrf {
            b = b.header("x-haily-csrf", "1");
        }
        let req = match body {
            Some(v) => b
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(v.to_string()))
                .unwrap(),
            None => b.body(Body::empty()).unwrap(),
        };
        self.raw(req).await
    }

    pub async fn get(&self, auth: &Auth, path: &str) -> Res {
        self.call(auth, Method::GET, path, None).await
    }
    pub async fn post(&self, auth: &Auth, path: &str, body: Value) -> Res {
        self.call(auth, Method::POST, path, Some(body)).await
    }
    pub async fn patch(&self, auth: &Auth, path: &str, body: Value) -> Res {
        self.call(auth, Method::PATCH, path, Some(body)).await
    }
    pub async fn put(&self, auth: &Auth, path: &str, body: Value) -> Res {
        self.call(auth, Method::PUT, path, Some(body)).await
    }
    pub async fn delete(&self, auth: &Auth, path: &str) -> Res {
        self.call(auth, Method::DELETE, path, None).await
    }

    /// Multipart upload with one file and text fields.
    pub async fn upload(
        &self,
        auth: &Auth,
        path: &str,
        fields: &[(&str, &str)],
        file: Option<(&str, &[u8])>,
    ) -> Res {
        let boundary = "XHAILYBOUNDARY";
        let mut body = Vec::new();
        for (k, v) in fields {
            body.extend_from_slice(
                format!(
                    "--{boundary}\r\nContent-Disposition: form-data; name=\"{k}\"\r\n\r\n{v}\r\n"
                )
                .as_bytes(),
            );
        }
        if let Some((name, bytes)) = file {
            body.extend_from_slice(
                format!("--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{name}\"\r\nContent-Type: application/octet-stream\r\n\r\n").as_bytes(),
            );
            body.extend_from_slice(bytes);
            body.extend_from_slice(b"\r\n");
        }
        body.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
        let mut b = Request::post(format!("/api/v1{path}")).header(
            header::CONTENT_TYPE,
            format!("multipart/form-data; boundary={boundary}"),
        );
        if let Some(t) = &auth.bearer {
            b = b.header(header::AUTHORIZATION, format!("Bearer {t}"));
        }
        if let Some(c) = &auth.cookie {
            b = b
                .header(header::COOKIE, format!("haily_session={c}"))
                .header("x-haily-csrf", "1");
        }
        self.raw(b.body(Body::from(body)).unwrap()).await
    }

    /// Run first-time setup; returns the owner's bearer auth.
    pub async fn setup(&self) -> Auth {
        let res = self
            .post(
                &Auth::default(),
                "/setup",
                json!({
                    "business_name": "Kopi Senja",
                    "timezone": "Asia/Jakarta",
                    "locale": "id",
                    "admin_name": "Budi Owner",
                    "login": "0812-1111-2222",
                    "password": "rahasia123",
                    "client": "app"
                }),
            )
            .await;
        assert_eq!(
            res.status,
            StatusCode::OK,
            "{}",
            String::from_utf8_lossy(&res.body)
        );
        Auth {
            bearer: Some(res.json()["token"].as_str().unwrap().to_string()),
            ..Default::default()
        }
    }

    /// Setup plus one location; returns (owner auth, location id).
    pub async fn setup_with_location(&self) -> (Auth, i64) {
        let admin = self.setup().await;
        let res = self
            .post(
                &admin,
                "/settings/locations",
                json!({ "name": "Toko Utama", "address": "Jl. Merdeka 1", "lat": -6.2, "lng": 106.8, "radius_m": 100 }),
            )
            .await;
        assert_eq!(res.status, StatusCode::OK);
        (admin, res.json()["id"].as_i64().unwrap())
    }

    /// Add an employee and accept the invite; returns (employee id, employee auth).
    pub async fn add_employee(
        &self,
        admin: &Auth,
        location_id: i64,
        name: &str,
        phone: &str,
    ) -> (i64, Auth) {
        let res = self
            .post(
                admin,
                "/employees",
                json!({ "name": name, "phone": phone, "position": "Barista", "location_id": location_id,
                        "employment_type": "permanent", "join_date": "2026-01-05" }),
            )
            .await;
        assert_eq!(
            res.status,
            StatusCode::OK,
            "{}",
            String::from_utf8_lossy(&res.body)
        );
        let id = res.json()["id"].as_i64().unwrap();
        let path = res.json()["invite"]["path"].as_str().unwrap().to_string();
        let token = path.trim_start_matches("/i/");
        let res = self
            .post(
                &Auth::default(),
                &format!("/links/{token}"),
                json!({ "password": "karyawan123", "client": "app" }),
            )
            .await;
        assert_eq!(
            res.status,
            StatusCode::OK,
            "{}",
            String::from_utf8_lossy(&res.body)
        );
        let auth = Auth {
            bearer: Some(res.json()["token"].as_str().unwrap().to_string()),
            ..Default::default()
        };
        (id, auth)
    }
}

pub fn cookie_from(res: &Res) -> Option<String> {
    let v = res.headers.get(header::SET_COOKIE)?.to_str().ok()?;
    let first = v.split(';').next()?;
    let (_, value) = first.split_once('=')?;
    Some(value.to_string())
}

/// A tiny valid PNG (1x1).
pub fn png() -> Vec<u8> {
    let mut out = Vec::new();
    let img = image::RgbImage::from_pixel(4, 4, image::Rgb([200, 100, 50]));
    image::DynamicImage::ImageRgb8(img)
        .write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
        .unwrap();
    out
}
