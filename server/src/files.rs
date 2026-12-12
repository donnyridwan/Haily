//! Uploaded files under `<data>/files` and selfies under `<data>/photos`.
//! The type is checked from the content (magic bytes), never the extension.

use std::path::{Path, PathBuf};

use axum::body::Body;
use axum::extract::Multipart;
use axum::http::{HeaderValue, header};
use axum::response::Response;

use crate::auth::new_token;
use crate::error::ApiError;

pub const MAX_PHOTO: usize = 2 * 1024 * 1024;
pub const MAX_DOCUMENT: usize = 10 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Jpeg,
    Png,
    Webp,
    Pdf,
}

impl Kind {
    pub fn mime(self) -> &'static str {
        match self {
            Self::Jpeg => "image/jpeg",
            Self::Png => "image/png",
            Self::Webp => "image/webp",
            Self::Pdf => "application/pdf",
        }
    }
    pub fn ext(self) -> &'static str {
        match self {
            Self::Jpeg => "jpg",
            Self::Png => "png",
            Self::Webp => "webp",
            Self::Pdf => "pdf",
        }
    }
    pub fn is_image(self) -> bool {
        !matches!(self, Self::Pdf)
    }
}

pub fn sniff(bytes: &[u8]) -> Option<Kind> {
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some(Kind::Jpeg)
    } else if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        Some(Kind::Png)
    } else if bytes.len() > 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some(Kind::Webp)
    } else if bytes.starts_with(b"%PDF-") {
        Some(Kind::Pdf)
    } else {
        None
    }
}

/// One uploaded file plus the text fields of a multipart form.
#[derive(Default)]
pub struct Form {
    pub fields: std::collections::HashMap<String, String>,
    pub file: Option<Upload>,
}

pub struct Upload {
    pub name: String,
    pub bytes: Vec<u8>,
    pub kind: Kind,
}

impl Form {
    pub fn text(&self, key: &str) -> Option<&str> {
        self.fields.get(key).map(String::as_str)
    }
}

/// Read a multipart form with at most one file (field `file`), limited to `max` bytes.
pub async fn read_form(mut mp: Multipart, max: usize) -> Result<Form, ApiError> {
    let mut form = Form::default();
    while let Some(field) = mp
        .next_field()
        .await
        .map_err(|_| ApiError::bad_request("common.bad_request"))?
    {
        let name = field.name().unwrap_or_default().to_string();
        if name == "file" {
            let file_name = field
                .file_name()
                .unwrap_or("file")
                .chars()
                .filter(|c| !c.is_control() && *c != '/' && *c != '\\')
                .take(120)
                .collect::<String>();
            let bytes = field
                .bytes()
                .await
                .map_err(|_| ApiError::validation("file", "upload.too_large"))?;
            if bytes.is_empty() {
                continue;
            }
            if bytes.len() > max {
                return Err(ApiError::validation("file", "upload.too_large"));
            }
            let kind = sniff(&bytes).ok_or(ApiError::validation("file", "upload.bad_type"))?;
            form.file = Some(Upload {
                name: if file_name.is_empty() {
                    "file".into()
                } else {
                    file_name
                },
                bytes: bytes.to_vec(),
                kind,
            });
        } else {
            let text = field
                .text()
                .await
                .map_err(|_| ApiError::bad_request("common.bad_request"))?;
            if text.len() > 20_000 {
                return Err(ApiError::validation("form", "validation.too_long"));
            }
            form.fields.insert(name, text);
        }
    }
    Ok(form)
}

/// Write `bytes` to `<root>/<dir>/<random>.<ext>` and return the path relative to `root`.
pub async fn store(root: &Path, dir: &str, ext: &str, bytes: &[u8]) -> Result<String, ApiError> {
    let rel = format!("{dir}/{}.{ext}", new_token());
    let full = root.join(&rel);
    if let Some(parent) = full.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }
    tokio::fs::write(&full, bytes).await?;
    Ok(rel)
}

/// Resolve a stored relative path safely under `root`.
pub fn resolve(root: &Path, rel: &str) -> Option<PathBuf> {
    if rel.contains("..") || rel.starts_with('/') {
        return None;
    }
    Some(root.join(rel))
}

pub async fn remove(root: &Path, rel: Option<&str>) {
    if let Some(p) = rel.and_then(|r| resolve(root, r)) {
        let _ = tokio::fs::remove_file(p).await;
    }
}

/// Serve a stored file. `download` adds `Content-Disposition: attachment`.
pub async fn serve(
    root: &Path,
    rel: &str,
    download_name: Option<&str>,
) -> Result<Response, ApiError> {
    let path = resolve(root, rel).ok_or_else(ApiError::not_found)?;
    let bytes = tokio::fs::read(&path)
        .await
        .map_err(|_| ApiError::not_found())?;
    let mime = sniff(&bytes)
        .map(Kind::mime)
        .unwrap_or("application/octet-stream");
    let mut res = Response::new(Body::from(bytes));
    let h = res.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static(mime));
    h.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("private, max-age=3600"),
    );
    if let Some(name) = download_name {
        let safe: String = name
            .chars()
            .filter(|c| c.is_ascii_graphic() || *c == ' ')
            .filter(|c| *c != '"')
            .collect();
        if let Ok(v) = HeaderValue::from_str(&format!("attachment; filename=\"{safe}\"")) {
            h.insert(header::CONTENT_DISPOSITION, v);
        }
    }
    Ok(res)
}

/// At most this many images are decoded at once (one per core, at least 2): a burst
/// of clock-ins then queues briefly instead of holding 100 decoded photos in memory.
fn image_slot() -> SlotGuard {
    static SLOTS: std::sync::OnceLock<(std::sync::Mutex<usize>, std::sync::Condvar)> =
        std::sync::OnceLock::new();
    let (lock, cv) = SLOTS.get_or_init(|| {
        let n = std::thread::available_parallelism().map_or(2, |n| n.get().max(2));
        (std::sync::Mutex::new(n), std::sync::Condvar::new())
    });
    let mut free = lock.lock().unwrap_or_else(|e| e.into_inner());
    while *free == 0 {
        free = cv.wait(free).unwrap_or_else(|e| e.into_inner());
    }
    *free -= 1;
    SlotGuard(lock, cv)
}

struct SlotGuard(
    &'static std::sync::Mutex<usize>,
    &'static std::sync::Condvar,
);

impl Drop for SlotGuard {
    fn drop(&mut self) {
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) += 1;
        self.1.notify_one();
    }
}

/// Decode an image, shrink it to fit `max_side`, and re-encode as JPEG.
/// Re-encoding drops EXIF and any other metadata. Blocking: call from `spawn_blocking`.
pub fn reencode_jpeg(bytes: &[u8], max_side: u32, quality: u8) -> Result<Vec<u8>, ApiError> {
    let _slot = image_slot();
    // A small file can claim huge dimensions; cap what one decode may allocate
    // (a 50 MP phone photo needs about 150 MB) so a crafted upload cannot exhaust RAM.
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(10_000);
    limits.max_image_height = Some(10_000);
    limits.max_alloc = Some(200 * 1024 * 1024);
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| ApiError::validation("file", "upload.bad_image"))?;
    reader.limits(limits);
    let img = reader.decode().map_err(|e| match e {
        image::ImageError::Limits(_) => ApiError::validation("file", "upload.too_large"),
        _ => ApiError::validation("file", "upload.bad_image"),
    })?;
    let img = if img.width() > max_side || img.height() > max_side {
        img.resize(max_side, max_side, image::imageops::FilterType::Triangle)
    } else {
        img
    };
    // Transparent areas (logos) become white instead of black.
    let rgba = img.to_rgba8();
    let mut rgb = image::RgbImage::new(rgba.width(), rgba.height());
    for (x, y, p) in rgba.enumerate_pixels() {
        let a = p[3] as u32;
        let mix = |c: u8| ((c as u32 * a + 255 * (255 - a)) / 255) as u8;
        rgb.put_pixel(x, y, image::Rgb([mix(p[0]), mix(p[1]), mix(p[2])]));
    }
    let mut out = Vec::new();
    let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, quality);
    enc.encode_image(&rgb).map_err(|_| ApiError::internal())?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sniffs_by_content() {
        assert_eq!(sniff(&[0xFF, 0xD8, 0xFF, 0xE0]), Some(Kind::Jpeg));
        assert_eq!(sniff(b"%PDF-1.7"), Some(Kind::Pdf));
        assert_eq!(sniff(b"MZ\x90\x00"), None);
    }

    #[test]
    fn resolve_rejects_traversal() {
        let root = Path::new("/data/files");
        assert!(resolve(root, "../haily.db").is_none());
        assert!(resolve(root, "/etc/passwd").is_none());
        assert!(resolve(root, "docs/a.pdf").is_some());
    }

    #[test]
    fn reencode_strips_and_shrinks() {
        let img = image::RgbImage::from_pixel(2000, 1000, image::Rgb([200, 100, 50]));
        let mut png = Vec::new();
        image::DynamicImage::ImageRgb8(img)
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        let out = reencode_jpeg(&png, 720, 80).unwrap();
        assert_eq!(sniff(&out), Some(Kind::Jpeg));
        let decoded = image::load_from_memory(&out).unwrap();
        assert_eq!((decoded.width(), decoded.height()), (720, 360));
    }

    #[test]
    fn reencode_refuses_oversized_images() {
        // A tiny file that decodes to 10 001 px wide is refused before allocating.
        let img = image::GrayImage::new(10_001, 1);
        let mut png = Vec::new();
        image::DynamicImage::ImageLuma8(img)
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        let err = reencode_jpeg(&png, 720, 80).unwrap_err();
        assert_eq!(err.code, "upload.too_large");
    }
}
