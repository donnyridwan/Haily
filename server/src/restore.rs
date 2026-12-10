//! `haily restore <backup.zip>`: put a backup downloaded from Settings back into
//! the data directory. Run it while the server is stopped (install.sh does this).
//!
//! The current database is kept as `backups/pre-restore-<time>.db` first, so a
//! wrong file can be undone.

use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

const SQLITE_MAGIC: &[u8] = b"SQLite format 3\0";

#[derive(Debug)]
pub enum RestoreError {
    Io(io::Error),
    /// Not a zip, or no `haily.db` that is a SQLite database inside.
    NotABackup,
}

impl std::fmt::Display for RestoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "{e}"),
            Self::NotABackup => write!(f, "this file is not a HAILY backup (no haily.db inside)"),
        }
    }
}

impl From<io::Error> for RestoreError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}

/// Only these paths from the zip are written; everything else is ignored.
fn wanted(path: &Path) -> bool {
    let safe = path.components().all(|c| matches!(c, Component::Normal(_)));
    safe && (path == Path::new("haily.db")
        || path.starts_with("files")
        || path.starts_with("photos"))
}

/// Restore `zip_path` into `data_dir`. Returns the path of the kept previous database, if any.
pub fn restore(
    zip_path: &Path,
    data_dir: &Path,
    stamp: &str,
) -> Result<Option<PathBuf>, RestoreError> {
    let file = fs::File::open(zip_path)?;
    let mut zip = zip::ZipArchive::new(file).map_err(|_| RestoreError::NotABackup)?;

    // Check the database before touching anything.
    {
        let mut db = zip
            .by_name("haily.db")
            .map_err(|_| RestoreError::NotABackup)?;
        let mut head = [0u8; 16];
        io::Read::read_exact(&mut db, &mut head).map_err(|_| RestoreError::NotABackup)?;
        if head != SQLITE_MAGIC {
            return Err(RestoreError::NotABackup);
        }
    }

    fs::create_dir_all(data_dir.join("backups"))?;
    let current = data_dir.join("haily.db");
    let kept = if current.is_file() {
        let to = data_dir
            .join("backups")
            .join(format!("pre-restore-{stamp}.db"));
        fs::copy(&current, &to)?;
        Some(to)
    } else {
        None
    };
    for ext in ["haily.db-wal", "haily.db-shm"] {
        let _ = fs::remove_file(data_dir.join(ext));
    }
    let has_photos = zip
        .file_names()
        .any(|n| n.is_ok_and(|n| n.starts_with("photos/")));
    for dir in ["files"].into_iter().chain(has_photos.then_some("photos")) {
        let _ = fs::remove_dir_all(data_dir.join(dir));
    }

    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|_| RestoreError::NotABackup)?;
        let Some(rel) = entry.enclosed_name() else {
            continue;
        };
        if !wanted(&rel) {
            continue;
        }
        let out = data_dir.join(&rel);
        if entry.is_dir() {
            fs::create_dir_all(&out)?;
            continue;
        }
        if let Some(parent) = out.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut f = fs::File::create(&out)?;
        io::copy(&mut entry, &mut f)?;
    }
    Ok(kept)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn make_zip(path: &Path, entries: &[(&str, &[u8])]) {
        let mut z = zip::ZipWriter::new(fs::File::create(path).unwrap());
        for (name, data) in entries {
            z.start_file(*name, zip::write::SimpleFileOptions::default())
                .unwrap();
            z.write_all(data).unwrap();
        }
        z.finish().unwrap();
    }

    #[test]
    fn restores_db_and_files_and_keeps_the_old_db() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        fs::create_dir_all(data.join("files")).unwrap();
        fs::write(data.join("haily.db"), b"old").unwrap();
        fs::write(data.join("files/stale.pdf"), b"x").unwrap();
        let mut db = SQLITE_MAGIC.to_vec();
        db.extend_from_slice(b"new");
        let zip = dir.path().join("b.zip");
        make_zip(
            &zip,
            &[
                ("haily.db", &db),
                ("files/1/a.pdf", b"pdf"),
                ("README.txt", b"hi"),
                ("../evil", b"no"),
            ],
        );

        let kept = restore(&zip, &data, "20261210-0100").unwrap().unwrap();
        assert_eq!(fs::read(kept).unwrap(), b"old");
        assert_eq!(fs::read(data.join("haily.db")).unwrap(), db);
        assert_eq!(fs::read(data.join("files/1/a.pdf")).unwrap(), b"pdf");
        assert!(!data.join("files/stale.pdf").exists());
        assert!(!data.join("README.txt").exists());
        assert!(!dir.path().join("evil").exists());
    }

    #[test]
    fn refuses_a_zip_without_a_database() {
        let dir = tempfile::tempdir().unwrap();
        let zip = dir.path().join("b.zip");
        make_zip(&zip, &[("haily.db", b"not sqlite")]);
        assert!(matches!(
            restore(&zip, dir.path(), "x"),
            Err(RestoreError::NotABackup)
        ));
        assert!(matches!(
            restore(&dir.path().join("missing.zip"), dir.path(), "x"),
            Err(RestoreError::Io(_))
        ));
    }
}
