//! Passwords, sessions, and the extractors that guard API routes.
//!
//! Web: HttpOnly cookie (`SameSite=Lax`) plus a custom header on every request
//! that changes data (CSRF guard: other sites cannot set custom headers).
//! APK: `Authorization: Bearer <token>` kept in the device's secure storage.

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::Mutex;
use std::time::{Duration as StdDuration, Instant};

use argon2::Argon2;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderValue, Method, header};
use base64::Engine;
use sha2::{Digest, Sha256};
use sqlx::SqlitePool;
use time::{Duration, OffsetDateTime};

use crate::AppState;
use crate::error::ApiError;
use crate::timeutil::{fmt_ts, parse_ts};

pub const COOKIE_NAME: &str = "haily_session";
pub const CSRF_HEADER: &str = "x-haily-csrf";
pub const COOKIE_DAYS: i64 = 30;
pub const BEARER_DAYS: i64 = 180;
pub const MIN_PASSWORD: usize = 8;

// ---- Passwords --------------------------------------------------------------

pub async fn hash_password(password: String) -> Result<String, ApiError> {
    tokio::task::spawn_blocking(move || {
        let mut salt = [0u8; 16];
        getrandom::fill(&mut salt).map_err(|_| ApiError::internal())?;
        let salt = SaltString::encode_b64(&salt).map_err(|_| ApiError::internal())?;
        Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map(|h| h.to_string())
            .map_err(|_| ApiError::internal())
    })
    .await
    .map_err(|_| ApiError::internal())?
}

pub async fn verify_password(password: String, hash: String) -> bool {
    tokio::task::spawn_blocking(move || {
        PasswordHash::new(&hash)
            .map(|parsed| {
                Argon2::default()
                    .verify_password(password.as_bytes(), &parsed)
                    .is_ok()
            })
            .unwrap_or(false)
    })
    .await
    .unwrap_or(false)
}

pub fn check_password_rules(password: &str) -> Result<(), ApiError> {
    if password.chars().count() < MIN_PASSWORD {
        return Err(ApiError::validation("password", "auth.password_too_short"));
    }
    if password.len() > 256 {
        return Err(ApiError::validation("password", "validation.too_long"));
    }
    Ok(())
}

// ---- Tokens -----------------------------------------------------------------

/// 32 random bytes, URL-safe base64 (43 chars).
pub fn new_token() -> String {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).expect("system randomness");
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

pub fn token_hash(token: &str) -> String {
    let digest = Sha256::digest(token.as_bytes());
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

// ---- Login identifiers ------------------------------------------------------

/// Normalize a phone number to digits with the 62 country code:
/// `0812-3456-789`, `+62 812 3456 789` and `628123456789` all become `628123456789`.
pub fn normalize_phone(input: &str) -> Option<String> {
    let digits: String = input.chars().filter(|c| c.is_ascii_digit()).collect();
    let normalized = if let Some(rest) = digits.strip_prefix('0') {
        format!("62{rest}")
    } else if digits.starts_with("62") {
        digits
    } else if digits.starts_with('8') {
        format!("62{digits}")
    } else {
        digits
    };
    (8..=15).contains(&normalized.len()).then_some(normalized)
}

pub fn normalize_email(input: &str) -> Option<String> {
    let e = input.trim().to_lowercase();
    let (local, domain) = e.split_once('@')?;
    (!local.is_empty() && domain.contains('.') && !e.contains(' ') && e.len() <= 254).then_some(e)
}

/// A login is an email if it contains `@`, otherwise a phone number.
pub enum Login {
    Email(String),
    Phone(String),
}

pub fn parse_login(input: &str) -> Option<Login> {
    if input.contains('@') {
        normalize_email(input).map(Login::Email)
    } else {
        normalize_phone(input).map(Login::Phone)
    }
}

// ---- Sessions ---------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SessionKind {
    Cookie,
    Bearer,
}

impl SessionKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Cookie => "cookie",
            Self::Bearer => "bearer",
        }
    }
}

/// Create a session and return its token (only the hash is stored).
pub async fn create_session(
    db: &SqlitePool,
    user_id: i64,
    kind: SessionKind,
    now: OffsetDateTime,
    user_agent: Option<&str>,
) -> Result<String, sqlx::Error> {
    let token = new_token();
    let days = match kind {
        SessionKind::Cookie => COOKIE_DAYS,
        SessionKind::Bearer => BEARER_DAYS,
    };
    sqlx::query(
        "INSERT INTO sessions (token_hash, user_id, kind, created_at, last_seen_at, expires_at, user_agent)
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(token_hash(&token))
    .bind(user_id)
    .bind(kind.as_str())
    .bind(fmt_ts(now))
    .bind(fmt_ts(now))
    .bind(fmt_ts(now + Duration::days(days)))
    .bind(user_agent.map(|s| s.chars().take(200).collect::<String>()))
    .execute(db)
    .await?;
    Ok(token)
}

/// Is this request served over HTTPS (directly or behind Cloudflare Tunnel)?
pub fn is_https(headers: &HeaderMap) -> bool {
    let proto = headers
        .get("x-forwarded-proto")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    let visitor = headers
        .get("cf-visitor")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    proto.eq_ignore_ascii_case("https") || visitor.contains("https")
}

pub fn session_cookie(token: &str, secure: bool) -> HeaderValue {
    let max_age = COOKIE_DAYS * 24 * 3600;
    let secure = if secure { "; Secure" } else { "" };
    HeaderValue::from_str(&format!(
        "{COOKIE_NAME}={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age={max_age}{secure}"
    ))
    .expect("cookie header")
}

pub fn clear_cookie() -> HeaderValue {
    HeaderValue::from_static("haily_session=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0")
}

fn cookie_token(headers: &HeaderMap) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .find_map(|pair| {
            let (k, v) = pair.trim().split_once('=')?;
            (k == COOKIE_NAME && !v.is_empty()).then(|| v.to_string())
        })
}

fn bearer_token(headers: &HeaderMap) -> Option<String> {
    let v = headers.get(header::AUTHORIZATION)?.to_str().ok()?;
    let t = v.strip_prefix("Bearer ")?.trim();
    (!t.is_empty()).then(|| t.to_string())
}

/// Token of the current request, from the bearer header or the cookie.
pub fn request_token(headers: &HeaderMap) -> Option<(String, bool)> {
    bearer_token(headers)
        .map(|t| (t, false))
        .or_else(|| cookie_token(headers).map(|t| (t, true)))
}

/// The signed-in user. Use as an extractor on any authenticated route.
#[derive(Debug, Clone)]
pub struct CurrentUser {
    pub id: i64,
    pub name: String,
    pub is_admin: bool,
    pub is_owner: bool,
    /// Employee record, if this account is also an (active) employee.
    pub employee_id: Option<i64>,
    pub token_hash: String,
}

#[derive(sqlx::FromRow)]
struct SessionRow {
    user_id: i64,
    name: String,
    is_admin: i64,
    is_owner: i64,
    expires_at: String,
    last_seen_at: String,
    employee_id: Option<i64>,
}

impl FromRequestParts<AppState> for CurrentUser {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        if let Some(user) = parts.extensions.get::<CurrentUser>() {
            return Ok(user.clone());
        }
        let (token, via_cookie) =
            request_token(&parts.headers).ok_or_else(ApiError::unauthorized)?;
        let mutating = !matches!(parts.method, Method::GET | Method::HEAD | Method::OPTIONS);
        if via_cookie && mutating && !parts.headers.contains_key(CSRF_HEADER) {
            return Err(ApiError::new(
                axum::http::StatusCode::FORBIDDEN,
                "auth.csrf",
            ));
        }
        let hash = token_hash(&token);
        let row: Option<SessionRow> = sqlx::query_as(
            "SELECT s.user_id, u.name, u.is_admin, u.is_owner, s.expires_at, s.last_seen_at,
                    (SELECT e.id FROM employees e WHERE e.user_id = u.id AND e.active = 1) AS employee_id
             FROM sessions s JOIN users u ON u.id = s.user_id
             WHERE s.token_hash = ? AND u.active = 1",
        )
        .bind(&hash)
        .fetch_optional(&state.db)
        .await?;
        let row = row.ok_or_else(ApiError::unauthorized)?;
        let now = state.clock.now();
        if parse_ts(&row.expires_at).is_none_or(|e| e <= now) {
            return Err(ApiError::unauthorized());
        }
        // Sliding expiry, written at most once an hour.
        if parse_ts(&row.last_seen_at).is_none_or(|t| now - t > Duration::hours(1)) {
            let days = if via_cookie { COOKIE_DAYS } else { BEARER_DAYS };
            sqlx::query(
                "UPDATE sessions SET last_seen_at = ?, expires_at = ? WHERE token_hash = ?",
            )
            .bind(fmt_ts(now))
            .bind(fmt_ts(now + Duration::days(days)))
            .bind(&hash)
            .execute(&state.db)
            .await?;
        }
        let user = CurrentUser {
            id: row.user_id,
            name: row.name,
            is_admin: row.is_admin != 0,
            is_owner: row.is_owner != 0,
            employee_id: row.employee_id,
            token_hash: hash,
        };
        parts.extensions.insert(user.clone());
        Ok(user)
    }
}

/// An admin. Every admin endpoint takes this, so the role is checked on the server.
#[derive(Debug, Clone)]
pub struct AdminUser(pub CurrentUser);

impl FromRequestParts<AppState> for AdminUser {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let user = CurrentUser::from_request_parts(parts, state).await?;
        if !user.is_admin {
            return Err(ApiError::forbidden());
        }
        Ok(Self(user))
    }
}

/// A signed-in user with an active employee record (needed to clock in, request leave...).
#[derive(Debug, Clone)]
pub struct EmployeeUser {
    pub user: CurrentUser,
    pub employee_id: i64,
}

impl FromRequestParts<AppState> for EmployeeUser {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let user = CurrentUser::from_request_parts(parts, state).await?;
        let employee_id = user.employee_id.ok_or(ApiError::new(
            axum::http::StatusCode::FORBIDDEN,
            "auth.not_employee",
        ))?;
        Ok(Self { user, employee_id })
    }
}

// ---- Rate limiting ----------------------------------------------------------

/// Counts failed sign-ins per account and per IP. In memory: a restart resets it.
#[derive(Default)]
pub struct RateLimiter {
    failures: Mutex<HashMap<String, Vec<Instant>>>,
}

pub const MAX_FAILURES: usize = 10;
pub const WINDOW: StdDuration = StdDuration::from_secs(15 * 60);

impl RateLimiter {
    pub fn is_blocked(&self, key: &str) -> bool {
        let mut map = self.failures.lock().expect("limiter lock");
        let entry = map.entry(key.to_string()).or_default();
        entry.retain(|t| t.elapsed() < WINDOW);
        entry.len() >= MAX_FAILURES
    }

    pub fn record_failure(&self, key: &str) {
        let mut map = self.failures.lock().expect("limiter lock");
        if map.len() > 10_000 {
            map.retain(|_, v| v.iter().any(|t| t.elapsed() < WINDOW));
        }
        map.entry(key.to_string()).or_default().push(Instant::now());
    }

    pub fn reset(&self, key: &str) {
        self.failures.lock().expect("limiter lock").remove(key);
    }
}

/// Client IP: Cloudflare's header when behind the tunnel, else the socket address.
pub fn client_ip(headers: &HeaderMap, socket: Option<IpAddr>) -> String {
    headers
        .get("cf-connecting-ip")
        .and_then(|v| v.to_str().ok())
        .map(str::to_string)
        .or_else(|| socket.map(|ip| ip.to_string()))
        .unwrap_or_else(|| "unknown".into())
}

/// The socket peer address, when the server was started with connect info
/// (tests call the router without it).
pub struct PeerIp(pub Option<IpAddr>);

impl<S: Send + Sync> FromRequestParts<S> for PeerIp {
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        Ok(Self(
            parts
                .extensions
                .get::<axum::extract::ConnectInfo<std::net::SocketAddr>>()
                .map(|c| c.0.ip()),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phones_normalize_to_62() {
        assert_eq!(
            normalize_phone("0812-3456-789").as_deref(),
            Some("628123456789")
        );
        assert_eq!(
            normalize_phone("+62 812 3456 789").as_deref(),
            Some("628123456789")
        );
        assert_eq!(
            normalize_phone("8123456789").as_deref(),
            Some("628123456789")
        );
        assert_eq!(normalize_phone("12"), None);
    }

    #[test]
    fn emails_normalize() {
        assert_eq!(
            normalize_email(" Rina@Toko.ID ").as_deref(),
            Some("rina@toko.id")
        );
        assert_eq!(normalize_email("rina@toko"), None);
        assert_eq!(normalize_email("@toko.id"), None);
    }

    #[test]
    fn tokens_are_random_and_hashed() {
        let a = new_token();
        let b = new_token();
        assert_ne!(a, b);
        assert_eq!(a.len(), 43);
        assert_eq!(token_hash(&a).len(), 64);
        assert_eq!(token_hash(&a), token_hash(&a));
    }

    #[test]
    fn limiter_blocks_after_max_failures() {
        let l = RateLimiter::default();
        for _ in 0..MAX_FAILURES {
            assert!(!l.is_blocked("k"));
            l.record_failure("k");
        }
        assert!(l.is_blocked("k"));
        l.reset("k");
        assert!(!l.is_blocked("k"));
    }

    #[tokio::test]
    async fn password_hash_roundtrip() {
        let h = hash_password("rahasia123".into()).await.unwrap();
        assert!(verify_password("rahasia123".into(), h.clone()).await);
        assert!(!verify_password("salah".into(), h).await);
    }
}
