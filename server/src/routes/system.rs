//! Backups (daily automatic + download as zip) and deleting stored selfies.

use std::io::Write;
use std::path::{Path as FsPath, PathBuf};

use axum::body::Body;
use axum::extract::{Query, State};
use axum::http::{HeaderValue, header};
use axum::response::Response;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::AppState;
use crate::activity;
use crate::auth::AdminUser;
use crate::error::{ApiError, ApiResult};
use crate::routes::business;
use crate::timeutil::local_date;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/settings/backups", get(list).post(create_now))
        .route("/settings/backups/download", get(download))
        .route("/settings/photos/purge", post(purge_photos))
}

const KEEP_DAILY: usize = 7;

fn backups(dir: &FsPath) -> Vec<(String, u64, String)> {
    let mut out: Vec<(String, u64, String)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let meta = e.metadata().ok()?;
            let modified = meta
                .modified()
                .ok()
                .map(time::OffsetDateTime::from)
                .map(crate::timeutil::fmt_ts)?;
            name.ends_with(".db")
                .then_some((name, meta.len(), modified))
        })
        .collect();
    out.sort_by(|a, b| b.2.cmp(&a.2));
    out
}

/// Write today's daily backup if missing and keep the newest seven.
pub async fn daily_backup(state: &AppState) -> ApiResult<Option<PathBuf>> {
    let Ok(biz) = business(&state.db).await else {
        return Ok(None);
    };
    let today = local_date(state.clock.now(), &biz.timezone);
    let dir = state.backups_dir();
    let name = format!("daily-{}.db", crate::timeutil::fmt_date(today));
    let path = dir.join(&name);
    if path.exists() {
        return Ok(None);
    }
    std::fs::create_dir_all(&dir)?;
    sqlx::query("VACUUM INTO ?")
        .bind(path.to_string_lossy().into_owned())
        .execute(&state.db)
        .await?;
    let mut daily: Vec<String> = backups(&dir)
        .into_iter()
        .map(|b| b.0)
        .filter(|n| n.starts_with("daily-"))
        .collect();
    daily.sort();
    while daily.len() > KEEP_DAILY {
        let _ = std::fs::remove_file(dir.join(daily.remove(0)));
    }
    Ok(Some(path))
}

/// Number and total size of stored selfies.
fn dir_usage(root: &FsPath) -> (u64, u64) {
    let (mut files, mut bytes) = (0, 0);
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            match entry.metadata() {
                Ok(m) if m.is_dir() => stack.push(entry.path()),
                Ok(m) => {
                    files += 1;
                    bytes += m.len();
                }
                Err(_) => {}
            }
        }
    }
    (files, bytes)
}

async fn list(State(state): State<AppState>, AdminUser(_): AdminUser) -> ApiResult<Json<Value>> {
    let rows: Vec<Value> = backups(&state.backups_dir())
        .into_iter()
        .map(|(name, size, at)| json!({ "name": name, "size": size, "created_at": at }))
        .collect();
    let photos_dir = state.photos_dir();
    let (files, bytes) = tokio::task::spawn_blocking(move || dir_usage(&photos_dir))
        .await
        .map_err(|_| ApiError::internal())?;
    Ok(Json(
        json!({ "rows": rows, "photos": { "files": files, "bytes": bytes } }),
    ))
}

async fn create_now(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
) -> ApiResult<Json<Value>> {
    let path = crate::db::backup_to(&state.db, &state.backups_dir(), "manual").await?;
    let mut conn = state.db.acquire().await?;
    activity::log(
        &mut conn,
        state.clock.now(),
        Some(admin.id),
        "backup.created",
        None,
        json!({}),
    )
    .await?;
    Ok(Json(
        json!({ "name": path.file_name().map(|n| n.to_string_lossy().into_owned()) }),
    ))
}

#[derive(Deserialize)]
struct DownloadQuery {
    /// Include attendance selfies (can be large).
    photos: Option<bool>,
    /// A stored backup from the list instead of a fresh copy of the database.
    name: Option<String>,
}

fn add_dir(
    zip: &mut zip::ZipWriter<std::fs::File>,
    root: &FsPath,
    prefix: &str,
) -> std::io::Result<()> {
    let opts =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let p = entry.path();
            if p.is_dir() {
                stack.push(p);
            } else if let Ok(rel) = p.strip_prefix(root) {
                let name = format!("{prefix}/{}", rel.to_string_lossy().replace('\\', "/"));
                zip.start_file(name, opts).map_err(std::io::Error::other)?;
                std::io::copy(&mut std::fs::File::open(&p)?, zip)?;
            }
        }
    }
    Ok(())
}

/// Zip of a fresh database copy plus uploaded files (and optionally selfies).
async fn download(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Query(q): Query<DownloadQuery>,
) -> ApiResult<Response> {
    let dir = state.data_dir.join("tmp");
    std::fs::create_dir_all(&dir)?;
    // Only names from the backups listing are accepted, so no path can escape the folder.
    let (db_copy, temporary) = match q.name.as_deref() {
        Some(n) => {
            if !backups(&state.backups_dir()).iter().any(|b| b.0 == n) {
                return Err(ApiError::not_found());
            }
            (state.backups_dir().join(n), false)
        }
        None => (crate::db::backup_to(&state.db, &dir, "haily").await?, true),
    };
    let zip_path = dir.join(format!("{}.zip", crate::auth::new_token()));
    let (files_dir, photos_dir, zp, dbp) = (
        state.files_dir(),
        state.photos_dir(),
        zip_path.clone(),
        db_copy.clone(),
    );
    let with_photos = q.photos.unwrap_or(false);
    tokio::task::spawn_blocking(move || -> std::io::Result<()> {
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&zp)?);
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        zip.start_file("haily.db", opts)
            .map_err(std::io::Error::other)?;
        std::io::copy(&mut std::fs::File::open(&dbp)?, &mut zip)?;
        add_dir(&mut zip, &files_dir, "files")?;
        if with_photos {
            add_dir(&mut zip, &photos_dir, "photos")?;
        }
        zip.start_file("README.txt", opts)
            .map_err(std::io::Error::other)?;
        zip.write_all(b"HAILY backup. Restore with: ./install.sh restore <this-file.zip>\n")?;
        zip.finish().map_err(std::io::Error::other)?;
        Ok(())
    })
    .await
    .map_err(|_| ApiError::internal())??;
    if temporary {
        let _ = std::fs::remove_file(&db_copy);
    }
    let file = tokio::fs::File::open(&zip_path).await?;
    let len = file.metadata().await?.len();
    // Unlinked while open: the data stays readable until the stream ends.
    let _ = std::fs::remove_file(&zip_path);
    let stream = futures_util::stream::unfold(file, |mut f| async move {
        use tokio::io::AsyncReadExt;
        let mut buf = vec![0u8; 64 * 1024];
        match f.read(&mut buf).await {
            Ok(0) => None,
            Ok(n) => {
                buf.truncate(n);
                Some((Ok::<_, std::io::Error>(axum::body::Bytes::from(buf)), f))
            }
            Err(e) => Some((Err(e), f)),
        }
    });
    let mut conn = state.db.acquire().await?;
    activity::log(
        &mut conn,
        state.clock.now(),
        Some(admin.id),
        "backup.downloaded",
        None,
        json!({ "photos": with_photos, "name": q.name }),
    )
    .await?;
    let biz = business(&state.db).await?;
    let mut res = Response::new(Body::from_stream(stream));
    let h = res.headers_mut();
    h.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/zip"),
    );
    h.insert(header::CONTENT_LENGTH, HeaderValue::from(len));
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    let name = format!(
        "haily-backup-{}.zip",
        crate::timeutil::fmt_date(local_date(state.clock.now(), &biz.timezone))
    );
    if let Ok(v) = HeaderValue::from_str(&format!("attachment; filename=\"{name}\"")) {
        h.insert(header::CONTENT_DISPOSITION, v);
    }
    Ok(res)
}

async fn purge_photos(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
) -> ApiResult<Json<Value>> {
    let n = crate::routes::attendance::purge_all_photos(&state).await?;
    let mut conn = state.db.acquire().await?;
    activity::log(
        &mut conn,
        state.clock.now(),
        Some(admin.id),
        "photos.purged",
        None,
        json!({ "files": n }),
    )
    .await?;
    Ok(Json(json!({ "deleted": n })))
}
