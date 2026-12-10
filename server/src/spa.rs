//! Serves the SvelteKit build embedded in the binary.
//!
//! In debug builds rust-embed reads `web/build` from disk, so a fresh
//! `npm run build` shows up without recompiling the server.

use axum::body::Body;
use axum::http::{HeaderValue, Method, StatusCode, Uri, header};
use axum::response::{IntoResponse, Response};
use base64::Engine;
use rust_embed::Embed;
use sha2::{Digest, Sha256};

#[derive(Embed)]
#[folder = "../web/build"]
#[allow_missing = true]
struct Assets;

/// Shown when the server was built without the web app (e.g. `cargo run` before `npm run build`).
const NOT_BUILT: &str = "<!doctype html><meta charset=utf-8><title>HAILY</title>\
<p>HAILY server is running. The web app is not built yet: run <code>npm run build</code> in <code>web/</code>.</p>";

pub async fn serve(method: Method, uri: Uri) -> Response {
    if method != Method::GET && method != Method::HEAD {
        return StatusCode::METHOD_NOT_ALLOWED.into_response();
    }
    let path = uri.path().trim_start_matches('/');
    if !path.is_empty() {
        if let Some(file) = Assets::get(path) {
            return file_response(path, file.data.into_owned());
        }
        // Missing static asset (has an extension): real 404 instead of the SPA shell.
        let last = path.rsplit('/').next().unwrap_or_default();
        if last.contains('.') {
            return StatusCode::NOT_FOUND.into_response();
        }
    }
    // Client-side route: hand out the SPA shell.
    match Assets::get("index.html") {
        Some(file) => file_response("index.html", file.data.into_owned()),
        None => html_response(NOT_BUILT.as_bytes().to_vec()),
    }
}

fn file_response(path: &str, bytes: Vec<u8>) -> Response {
    let mime = mime_guess::from_path(path).first_or_octet_stream();
    let cache = if path.starts_with("_app/immutable/") {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };
    let mut res = Response::new(Body::from(bytes));
    let headers = res.headers_mut();
    if let Ok(v) = HeaderValue::from_str(mime.as_ref()) {
        headers.insert(header::CONTENT_TYPE, v);
    }
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static(cache));
    res
}

fn html_response(bytes: Vec<u8>) -> Response {
    let mut res = Response::new(Body::from(bytes));
    res.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/html; charset=utf-8"),
    );
    res.headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    res
}

/// `'sha256-…'` sources for the inline `<script>` blocks of the embedded
/// `index.html` (SvelteKit's bootstrap), so the CSP can forbid other inline code.
pub fn inline_script_hashes() -> Vec<String> {
    Assets::get("index.html")
        .map(|f| script_hashes(&String::from_utf8_lossy(&f.data)))
        .unwrap_or_default()
}

/// Hash the body of every `<script>` without a `src` attribute.
pub fn script_hashes(html: &str) -> Vec<String> {
    let mut hashes = Vec::new();
    let mut rest = html;
    while let Some(start) = rest.find("<script") {
        rest = &rest[start..];
        let Some(tag_end) = rest.find('>') else { break };
        let tag = &rest[..tag_end];
        let body_start = tag_end + 1;
        let Some(close) = rest[body_start..].find("</script>") else {
            break;
        };
        let body = &rest[body_start..body_start + close];
        if !tag.contains("src=") && !body.is_empty() {
            let digest = Sha256::digest(body.as_bytes());
            let b64 = base64::engine::general_purpose::STANDARD.encode(digest);
            hashes.push(format!("'sha256-{b64}'"));
        }
        rest = &rest[body_start + close..];
    }
    hashes
}

/// Every embedded web file as (path, bytes), sorted by path. Used to build the
/// live-update bundle for the Android app.
pub fn embedded_files() -> Vec<(String, Vec<u8>)> {
    let mut names: Vec<String> = Assets::iter().map(|n| n.into_owned()).collect();
    names.sort();
    names
        .into_iter()
        .filter_map(|n| Assets::get(&n).map(|f| (n, f.data.into_owned())))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::script_hashes;

    #[test]
    fn hashes_only_inline_scripts() {
        let html = "<script src=\"/a.js\"></script><div><script>\n  alert(1)\n</script></div>";
        let hashes = script_hashes(html);
        assert_eq!(hashes.len(), 1);
        // sha256 of "\n  alert(1)\n", base64
        assert!(hashes[0].starts_with("'sha256-") && hashes[0].ends_with("='"));
    }

    #[test]
    fn no_scripts_no_hashes() {
        assert!(script_hashes("<p>hi</p>").is_empty());
    }
}
