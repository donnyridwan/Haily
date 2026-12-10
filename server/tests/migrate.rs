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
