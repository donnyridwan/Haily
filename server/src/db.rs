//! SQLite connection and migrations.
//!
//! Rule: the database is backed up automatically before any migration runs.

use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use sqlx::migrate::Migrator;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous};
use sqlx::{Row, SqlitePool};

/// Migrations shipped inside the binary.
pub static MIGRATOR: Migrator = sqlx::migrate!("./migrations");

/// Open (and create if needed) the database in WAL mode.
pub async fn connect(path: &Path) -> Result<SqlitePool, sqlx::Error> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(sqlx::Error::Io)?;
    }
    let options = SqliteConnectOptions::from_str("sqlite://")?
        .filename(path)
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .synchronous(SqliteSynchronous::Normal)
        .foreign_keys(true)
        .busy_timeout(Duration::from_secs(5));
    SqlitePoolOptions::new()
        .max_connections(8)
        .connect_with(options)
        .await
}

/// In-memory database for tests. A single connection so every query sees the same data.
pub async fn connect_memory() -> Result<SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::from_str("sqlite::memory:")?.foreign_keys(true);
    SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
}

/// Versions of migrations in `migrator` that have not been applied yet.
pub async fn pending_versions(
    pool: &SqlitePool,
    migrator: &Migrator,
) -> Result<Vec<i64>, sqlx::Error> {
    let has_table: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = '_sqlx_migrations'",
    )
    .fetch_one(pool)
    .await?;
    let applied: Vec<i64> = if has_table > 0 {
        sqlx::query("SELECT version FROM _sqlx_migrations WHERE success = 1")
            .fetch_all(pool)
            .await?
            .iter()
            .map(|row| row.get::<i64, _>(0))
            .collect()
    } else {
        Vec::new()
    };
    Ok(migrator
        .iter()
        .filter(|m| m.migration_type.is_up_migration() && !applied.contains(&m.version))
        .map(|m| m.version)
        .collect())
}

/// Copy the live database to `dir` with `VACUUM INTO` (consistent even while in use).
pub async fn backup_to(
    pool: &SqlitePool,
    dir: &Path,
    prefix: &str,
) -> Result<PathBuf, sqlx::Error> {
    std::fs::create_dir_all(dir).map_err(sqlx::Error::Io)?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or_default();
    let path = dir.join(format!("{prefix}-{stamp}.db"));
    sqlx::query("VACUUM INTO ?")
        .bind(path.to_string_lossy().into_owned())
        .execute(pool)
        .await?;
    Ok(path)
}

/// Run pending migrations. When there is something to migrate and the database
/// already holds tables, a backup is written to `backups_dir` first.
/// Returns the backup path, if one was made.
pub async fn migrate_with_backup(
    pool: &SqlitePool,
    migrator: &Migrator,
    backups_dir: &Path,
) -> Result<Option<PathBuf>, sqlx::Error> {
    let pending = pending_versions(pool, migrator).await?;
    if pending.is_empty() {
        return Ok(None);
    }
    let tables: i64 = sqlx::query_scalar("SELECT count(*) FROM sqlite_master WHERE type = 'table'")
        .fetch_one(pool)
        .await?;
    let backup = if tables > 0 {
        let path = backup_to(pool, backups_dir, "pre-migrate").await?;
        tracing::info!(path = %path.display(), pending = ?pending, "database backed up before migration");
        Some(path)
    } else {
        None
    };
    migrator.run(pool).await?;
    Ok(backup)
}
