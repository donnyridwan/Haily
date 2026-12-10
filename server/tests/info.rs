//! M6/M7: announcements, notifications, activity log, backups, contract reminders.

mod common;

use axum::http::StatusCode;
use common::TestApp;
use serde_json::json;

#[tokio::test]
async fn announcements_reach_the_right_people() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let other = app
        .post(
            &admin,
            "/settings/locations",
            json!({ "name": "Cabang", "radius_m": 100 }),
        )
        .await
        .json()["id"]
        .as_i64()
        .unwrap();
    let (_, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let (_, joko) = app
        .add_employee(&admin, other, "Joko", "081377778888")
        .await;

    let r = app
        .upload(
            &admin,
            "/announcements",
            &[("title", "Libur Natal"), ("body", "Toko tutup 25 Des")],
            None,
        )
        .await;
    assert_eq!(
        r.status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&r.body)
    );
    let all = r.json()["id"].as_i64().unwrap();
    app.upload(
        &admin,
        "/announcements",
        &[
            ("title", "Stok opname"),
            ("body", "Cabang saja"),
            ("location_id", &other.to_string()),
        ],
        None,
    )
    .await;

    // The author's own read does not count towards "read by n of total".
    let list = app.get(&admin, "/announcements").await.json();
    let row = |id: i64| {
        list["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["id"] == id)
            .unwrap()
            .clone()
    };
    assert_eq!(row(all)["read_count"], 0);
    assert_eq!(row(all)["audience"], 2);

    let s = app.get(&sari, "/announcements").await.json();
    assert_eq!(s["rows"].as_array().unwrap().len(), 1);
    assert_eq!(s["unread"], 1);
    let j = app.get(&joko, "/announcements").await.json();
    assert_eq!(j["rows"].as_array().unwrap().len(), 2);

    let a = app
        .get(&sari, &format!("/announcements/{all}"))
        .await
        .json();
    assert_eq!(a["read"], true);
    assert_eq!(app.get(&sari, "/announcements").await.json()["unread"], 0);
    let list = app.get(&admin, "/announcements").await.json();
    let read_count = list["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["id"] == all)
        .unwrap()["read_count"]
        .clone();
    assert_eq!(read_count, 1);
    let reads = app
        .get(&admin, &format!("/announcements/{all}/reads"))
        .await
        .json();
    assert_eq!(reads.as_array().unwrap().len(), 2);
    assert!(reads[0]["read_at"].is_string());

    let n = app.get(&sari, "/notifications").await.json();
    assert_eq!(n["unread"], 1);
    assert_eq!(n["rows"][0]["kind"], "announcement");
    app.post(&sari, "/notifications/read", json!({})).await;
    assert_eq!(app.get(&sari, "/notifications").await.json()["unread"], 0);

    assert_eq!(
        app.upload(
            &sari,
            "/announcements",
            &[("title", "x"), ("body", "y")],
            None
        )
        .await
        .status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        app.delete(&admin, &format!("/announcements/{all}"))
            .await
            .status,
        StatusCode::OK
    );
}

#[tokio::test]
async fn activity_log_lists_newest_first_with_names() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let log = app.get(&admin, "/activity?limit=5").await.json();
    let rows = log.as_array().unwrap();
    assert!(rows.len() >= 3);
    assert!(rows[0]["id"].as_i64() > rows[1]["id"].as_i64());
    let created = rows
        .iter()
        .find(|r| r["action"] == "employee.created")
        .unwrap();
    assert_eq!(created["target_name"], "Sari");
    assert_eq!(created["actor_name"], "Budi Owner");
    let filtered = app.get(&admin, "/activity?action=location").await.json();
    assert!(
        filtered
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["action"].as_str().unwrap().starts_with("location"))
    );
    // Day filter uses the business time zone (START is 7 Dec 2026, 08:00 in Asia/Jakarta).
    let today = app.get(&admin, "/activity?date=2026-12-07").await.json();
    assert_eq!(today.as_array().unwrap().len(), rows.len());
    let other = app.get(&admin, "/activity?date=2026-12-06").await.json();
    assert!(other.as_array().unwrap().is_empty());
    assert_eq!(
        app.get(&admin, "/activity?date=kemarin").await.json()["error"]["field"],
        "date"
    );
}

#[tokio::test]
async fn backups_daily_and_download() {
    let app = TestApp::new().await;
    let (admin, _) = app.setup_with_location().await;
    assert!(
        haily::routes::system::daily_backup(&app.state)
            .await
            .unwrap()
            .is_some()
    );
    assert!(
        haily::routes::system::daily_backup(&app.state)
            .await
            .unwrap()
            .is_none(),
        "once a day"
    );
    for d in 1..10 {
        app.clock.set(common::START + time::Duration::days(d));
        haily::routes::system::daily_backup(&app.state)
            .await
            .unwrap();
    }
    let list = app.get(&admin, "/settings/backups").await.json();
    let daily = list["rows"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["name"].as_str().unwrap().starts_with("daily-"))
        .count();
    assert_eq!(daily, 7);
    assert_eq!(list["photos"]["files"], 0);

    // A stored backup by name; anything not in the list is refused.
    let name = list["rows"][0]["name"].as_str().unwrap();
    let z = app
        .get(&admin, &format!("/settings/backups/download?name={name}"))
        .await;
    assert_eq!(&z.body[..2], b"PK");
    let z = app
        .get(&admin, "/settings/backups/download?name=../haily.db")
        .await;
    assert_eq!(z.status, StatusCode::NOT_FOUND);

    let z = app.get(&admin, "/settings/backups/download").await;
    assert_eq!(z.status, StatusCode::OK);
    assert_eq!(&z.body[..2], b"PK");
    let archive = zip::ZipArchive::new(std::io::Cursor::new(z.body)).unwrap();
    assert!(
        archive
            .file_names()
            .any(|n| n.is_ok_and(|n| n == "haily.db"))
    );
}

#[tokio::test]
async fn contract_ending_notifies_admins_once() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (emp, _) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let png = common::png();
    app.upload(
        &admin,
        &format!("/employees/{emp}/documents"),
        &[
            ("doc_type", "contract"),
            ("contract_start", "2026-01-01"),
            ("contract_end", "2026-12-31"),
        ],
        Some(("k.png", &png)),
    )
    .await;
    haily::tasks::contract_reminders(&app.state).await.unwrap();
    haily::tasks::contract_reminders(&app.state).await.unwrap();
    let n = app.get(&admin, "/notifications").await.json();
    let count = n["rows"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["kind"] == "contract_ending")
        .count();
    assert_eq!(count, 1);
}
