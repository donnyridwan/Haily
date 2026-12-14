use std::fs;
use std::path::Path;

use haily::db;
use sqlx::migrate::Migrator;

fn write_migration(dir: &Path, name: &str, sql: &str) {
    fs::create_dir_all(dir).unwrap();
    fs::write(dir.join(name), sql).unwrap();
}

#[tokio::test]
async fn fresh_database_migrates_without_backup() {
    let tmp = tempfile::tempdir().unwrap();
    let pool = db::connect(&tmp.path().join("haily.db")).await.unwrap();
    let backup = db::migrate_with_backup(&pool, &db::MIGRATOR, &tmp.path().join("backups"))
        .await
        .unwrap();
    assert!(backup.is_none());
    assert!(
        db::pending_versions(&pool, &db::MIGRATOR)
            .await
            .unwrap()
            .is_empty()
    );

    let mode: String = sqlx::query_scalar("PRAGMA journal_mode")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(mode, "wal");
}

#[tokio::test]
async fn existing_database_is_backed_up_before_new_migration() {
    let tmp = tempfile::tempdir().unwrap();
    let migrations = tmp.path().join("migrations");
    let backups = tmp.path().join("backups");
    let pool = db::connect(&tmp.path().join("haily.db")).await.unwrap();

    write_migration(
        &migrations,
        "0001_people.sql",
        "CREATE TABLE people (name TEXT NOT NULL);",
    );
    let m1 = Migrator::new(migrations.as_path()).await.unwrap();
    assert!(
        db::migrate_with_backup(&pool, &m1, &backups)
            .await
            .unwrap()
            .is_none()
    );
    sqlx::query("INSERT INTO people (name) VALUES ('Rina')")
        .execute(&pool)
        .await
        .unwrap();

    // Nothing pending: no backup on a normal restart.
    assert!(
        db::migrate_with_backup(&pool, &m1, &backups)
            .await
            .unwrap()
            .is_none()
    );

    write_migration(
        &migrations,
        "0002_age.sql",
        "ALTER TABLE people ADD COLUMN age INTEGER;",
    );
    let m2 = Migrator::new(migrations.as_path()).await.unwrap();
    assert_eq!(db::pending_versions(&pool, &m2).await.unwrap(), vec![2]);

    let backup = db::migrate_with_backup(&pool, &m2, &backups)
        .await
        .unwrap()
        .expect("backup expected");
    assert!(backup.starts_with(&backups));

    // The backup holds the data and the schema from before the migration.
    let copy = db::connect(&backup).await.unwrap();
    let name: String = sqlx::query_scalar("SELECT name FROM people")
        .fetch_one(&copy)
        .await
        .unwrap();
    assert_eq!(name, "Rina");
    let cols: Vec<String> = sqlx::query_scalar("SELECT name FROM pragma_table_info('people')")
        .fetch_all(&copy)
        .await
        .unwrap();
    assert_eq!(cols, vec!["name".to_string()]);

    // The live database has the new column.
    let cols: Vec<String> = sqlx::query_scalar("SELECT name FROM pragma_table_info('people')")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(cols, vec!["name".to_string(), "age".to_string()]);
}

#[tokio::test]
async fn v11_migration_keeps_requests() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("migrations");
    fs::create_dir_all(&dir).unwrap();
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("migrations");
    let mut names: Vec<_> = fs::read_dir(&src)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    for n in names.iter().filter(|n| n.as_str() < "0009") {
        fs::copy(src.join(n), dir.join(n)).unwrap();
    }
    let pool = db::connect(&tmp.path().join("haily.db")).await.unwrap();
    Migrator::new(dir.as_path())
        .await
        .unwrap()
        .run(&pool)
        .await
        .unwrap();
    for sql in [
        "INSERT INTO locations (id, name, created_at) VALUES (1, 'Toko', 'x')",
        "INSERT INTO users (id, name, created_at) VALUES (1, 'Rina', 'x')",
        "INSERT INTO employees (id, user_id, position, location_id, employment_type, join_date, created_at, updated_at)
         VALUES (1, 1, 'Kasir', 1, 'permanent', '2026-01-01', 'x', 'x')",
        "INSERT INTO requests (id, employee_id, kind, start_date, end_date, days, created_at, updated_at)
         VALUES (7, 1, 'leave', '2026-12-10', '2026-12-11', 2, 'x', 'x')",
    ] {
        sqlx::query(sqlx::AssertSqlSafe(sql)).execute(&pool).await.unwrap();
    }

    db::MIGRATOR.run(&pool).await.unwrap();

    let (kind, days, payload): (String, i64, Option<String>) =
        sqlx::query_as("SELECT kind, days, payload FROM requests WHERE id = 7")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!((kind.as_str(), days, payload), ("leave", 2, None));
    sqlx::query(
        "INSERT INTO requests (employee_id, kind, start_date, end_date, created_at, updated_at)
         VALUES (1, 'correction', '2026-12-11', '2026-12-11', 'x', 'x')",
    )
    .execute(&pool)
    .await
    .unwrap();
}
