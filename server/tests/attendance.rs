//! M3: clocking in/out, lateness, overnight shifts, flags, recaps, corrections.

mod common;

use axum::http::StatusCode;
use common::{Auth, Res, START, TestApp, png};
use serde_json::json;
use time::{Duration, OffsetDateTime};

/// WIB wall clock on Monday 7 Dec 2026 + `days`.
fn wib(days: i64, h: i64, m: i64) -> OffsetDateTime {
    // START is 08:00 WIB.
    START + Duration::days(days) + Duration::minutes(h * 60 + m - 480)
}

async fn clock(app: &TestApp, auth: &Auth, action: &str, lat: &str, lng: &str) -> Res {
    let photo = png();
    app.upload(
        auth,
        "/me/clock",
        &[
            ("action", action),
            ("lat", lat),
            ("lng", lng),
            ("accuracy", "12"),
        ],
        Some(("selfie.jpg", &photo)),
    )
    .await
}

#[tokio::test]
async fn on_time_then_late_then_out() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (emp_id, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let (_, joko) = app.add_employee(&admin, loc, "Joko", "081377778888").await;

    app.clock.set(wib(0, 8, 9));
    let today = app.get(&sari, "/me/today").await.json();
    assert_eq!(today["next_action"], "in");
    assert_eq!(today["status"], "not_yet");
    assert_eq!(today["plan"]["schedule"]["start_min"], 480);
    assert_eq!(today["rules"]["photo_retention_days"], 90);

    let r = clock(&app, &sari, "in", "-6.2002", "106.8").await;
    assert_eq!(
        r.status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&r.body)
    );
    assert_eq!(r.json()["record"]["late_minutes"], 0);
    assert_eq!(r.json()["flags"], json!([]));
    assert_eq!(r.json()["record"]["in_distance_m"], 22.0);
    // A second clock-in is refused.
    assert_eq!(
        clock(&app, &sari, "in", "-6.2", "106.8").await.code(),
        "attendance.already_clocked_in"
    );

    app.clock.set(wib(0, 8, 25));
    let r = clock(&app, &joko, "in", "-6.2", "106.8").await;
    assert_eq!(r.json()["record"]["late_minutes"], 25);

    app.clock.set(wib(0, 16, 40));
    let r = clock(&app, &sari, "out", "-6.2", "106.8").await;
    assert_eq!(r.json()["record"]["early_minutes"], 20);
    assert_eq!(
        app.get(&sari, "/me/today").await.json()["next_action"],
        "done"
    );
    assert_eq!(
        clock(&app, &sari, "out", "-6.2", "106.8").await.code(),
        "attendance.already_clocked_out"
    );

    let daily = app.get(&admin, "/attendance/daily").await.json();
    assert_eq!(daily["summary"]["clocked_in"], 2);
    assert_eq!(daily["summary"]["late"], 1);
    let sari_row = daily["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["employee_id"] == emp_id)
        .unwrap();
    assert_eq!(sari_row["status"], "present");
}

#[tokio::test]
async fn server_time_wins_and_flags_are_recorded() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (_, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    app.clock.set(wib(0, 7, 55));
    // The phone may claim any time; it is ignored (no such field is read).
    let photo = png();
    let r = app
        .upload(
            &sari,
            "/me/clock",
            &[
                ("action", "in"),
                ("lat", "-6.21"),
                ("lng", "106.8"),
                ("accuracy", "300"),
                ("mock", "1"),
                ("client_time", "2020-01-01T00:00:00Z"),
            ],
            Some(("s.jpg", &photo)),
        )
        .await;
    assert_eq!(r.status, StatusCode::OK);
    let flags = r.json()["flags"].clone();
    assert_eq!(flags, json!(["low_accuracy", "outside", "mock"]));
    assert_eq!(r.json()["record"]["in_at"], "2026-12-07T00:55:00Z");
    // Admins are notified about flagged clock-ins.
    let n: i64 =
        sqlx::query_scalar("SELECT count(*) FROM notifications WHERE kind = 'attendance_flagged'")
            .fetch_one(&app.state.db)
            .await
            .unwrap();
    assert_eq!(n, 1);
}

#[tokio::test]
async fn no_location_is_allowed_but_flagged_and_selfie_is_required() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (_, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let r = app
        .upload(&sari, "/me/clock", &[("action", "in")], None)
        .await;
    assert_eq!(r.code(), "attendance.selfie_required");
    let photo = png();
    let r = app
        .upload(
            &sari,
            "/me/clock",
            &[("action", "in")],
            Some(("s.jpg", &photo)),
        )
        .await;
    assert_eq!(r.json()["flags"], json!(["no_location"]));
    // The stored selfie is a JPEG (re-encoded, EXIF dropped).
    let id = r.json()["record"]["id"].as_i64().unwrap();
    let p = app
        .get(&sari, &format!("/attendance/records/{id}/photo/in"))
        .await;
    assert_eq!(p.status, StatusCode::OK);
    assert_eq!(&p.body[..2], &[0xFF, 0xD8]);
}

#[tokio::test]
async fn overnight_shift_clock_out_belongs_to_start_day() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (emp_id, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let r = app
        .post(
            &admin,
            "/shifts",
            json!({ "name": "Malam", "start_min": 1320, "end_min": 360 }),
        )
        .await;
    let shift = r.json()["id"].as_i64().unwrap();
    let r = app
        .put(
            &admin,
            "/schedule",
            json!({ "cells": [
            { "employee_id": emp_id, "work_date": "2026-12-07", "value": shift },
            { "employee_id": emp_id, "work_date": "2026-12-08", "value": "off" },
        ] }),
        )
        .await;
    assert_eq!(r.status, StatusCode::OK);

    app.clock.set(wib(0, 22, 5));
    let r = clock(&app, &sari, "in", "-6.2", "106.8").await;
    assert_eq!(r.json()["record"]["work_date"], "2026-12-07");
    assert_eq!(r.json()["record"]["late_minutes"], 0);

    // 06:10 the next morning.
    app.clock.set(wib(1, 6, 10));
    let today = app.get(&sari, "/me/today").await.json();
    assert_eq!(today["next_action"], "out");
    assert_eq!(today["work_date"], "2026-12-07");
    let r = clock(&app, &sari, "out", "-6.2", "106.8").await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.json()["record"]["work_date"], "2026-12-07");
    assert_eq!(r.json()["record"]["early_minutes"], 0);

    let month = app.get(&sari, "/me/attendance?month=2026-12").await.json();
    let day7 = month["days"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["date"] == "2026-12-07")
        .unwrap()
        .clone();
    assert_eq!(day7["status"], "present");
    assert_eq!(day7["missing_out"], false);
    let day8 = month["days"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["date"] == "2026-12-08")
        .unwrap()
        .clone();
    assert_eq!(day8["status"], "off");
}

#[tokio::test]
async fn late_clock_in_after_midnight_counts_for_night_shift() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (emp_id, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let shift = app
        .post(
            &admin,
            "/shifts",
            json!({ "name": "Malam", "start_min": 1320, "end_min": 360 }),
        )
        .await
        .json()["id"]
        .as_i64()
        .unwrap();
    app.put(
        &admin,
        "/schedule",
        json!({ "cells": [
        { "employee_id": emp_id, "work_date": "2026-12-07", "value": shift },
        { "employee_id": emp_id, "work_date": "2026-12-08", "value": shift },
    ] }),
    )
    .await;
    app.clock.set(wib(1, 0, 30));
    let r = clock(&app, &sari, "in", "-6.2", "106.8").await;
    assert_eq!(r.json()["record"]["work_date"], "2026-12-07");
    assert_eq!(r.json()["record"]["late_minutes"], 150);
}

#[tokio::test]
async fn forgot_to_clock_out_shows_missing_out() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (_, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    clock(&app, &sari, "in", "-6.2", "106.8").await;
    app.clock.set(wib(1, 7, 50));
    let today = app.get(&sari, "/me/today").await.json();
    assert_eq!(today["next_action"], "in");
    assert_eq!(today["yesterday_missing_out"], true);
    let daily = app.get(&admin, "/attendance/daily").await.json();
    assert_eq!(daily["summary"]["missing_out_yesterday"], 1);
    // Clocking in today works and does not close yesterday.
    let r = clock(&app, &sari, "in", "-6.2", "106.8").await;
    assert_eq!(r.json()["record"]["work_date"], "2026-12-08");
}

#[tokio::test]
async fn correction_and_alfa_are_logged() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (emp_id, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let (joko_id, _) = app.add_employee(&admin, loc, "Joko", "081377778888").await;
    app.clock.set(wib(1, 18, 0));

    let r = app.post(&admin, "/attendance/correct", json!({ "employee_id": emp_id, "work_date": "2026-12-07", "in_time": "08:30", "out_time": "17:00", "reason": "Lupa absen, HP mati" })).await;
    assert_eq!(
        r.status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&r.body)
    );
    let id = r.json()["id"].as_i64().unwrap();
    let d = app
        .get(&sari, &format!("/attendance/records/{id}"))
        .await
        .json();
    assert_eq!(d["record"]["late_minutes"], 30);
    assert_eq!(d["record"]["corrected"], true);
    assert_eq!(d["record"]["in_at"], "2026-12-07T01:30:00Z");
    assert_eq!(d["corrections"].as_array().unwrap().len(), 1);
    assert_eq!(app.post(&admin, "/attendance/correct", json!({ "employee_id": emp_id, "work_date": "2026-12-07", "in_time": "08:30", "reason": " " })).await.code(), "validation.required");

    let r = app
        .post(
            &admin,
            "/attendance/alfa",
            json!({ "employee_id": joko_id, "work_date": "2026-12-07", "reason": "Tanpa kabar" }),
        )
        .await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(
        app.post(
            &admin,
            "/attendance/alfa",
            json!({ "employee_id": emp_id, "work_date": "2026-12-07" })
        )
        .await
        .code(),
        "attendance.has_clock_in"
    );

    let monthly = app
        .get(&admin, "/attendance/monthly?month=2026-12")
        .await
        .json();
    let joko = monthly["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["employee_id"] == joko_id)
        .unwrap()
        .clone();
    assert_eq!(joko["counts"]["alfa"], 1);
    assert_eq!(
        joko["counts"]["absent"], 1,
        "Tuesday passed without clock-in"
    );
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM activity_log WHERE action IN ('attendance.corrected', 'attendance.alfa')")
        .fetch_one(&app.state.db)
        .await
        .unwrap();
    assert_eq!(n, 2);
    // Employees cannot correct.
    assert_eq!(app.post(&sari, "/attendance/correct", json!({ "employee_id": emp_id, "work_date": "2026-12-07", "in_time": "08:00", "reason": "x" })).await.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn approved_leave_shows_as_leave() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (emp_id, _) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    sqlx::query("INSERT INTO requests (employee_id, kind, status, leave_type_id, start_date, end_date, days, created_at, updated_at) VALUES (?, 'leave', 'approved', 1, '2026-12-08', '2026-12-08', 1, '', '')")
        .bind(emp_id)
        .execute(&app.state.db)
        .await
        .unwrap();
    app.clock.set(wib(2, 9, 0));
    let r = app
        .get(
            &admin,
            &format!("/attendance/employee/{emp_id}?month=2026-12"),
        )
        .await
        .json();
    let d8 = r["days"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["date"] == "2026-12-08")
        .unwrap()
        .clone();
    assert_eq!(d8["status"], "leave");
    assert_eq!(r["counts"]["leave"], 1);
}

#[tokio::test]
async fn schedule_week_and_copy() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (emp_id, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let shift = app
        .post(
            &admin,
            "/shifts",
            json!({ "name": "Pagi", "start_min": 420, "end_min": 900 }),
        )
        .await
        .json()["id"]
        .as_i64()
        .unwrap();
    app.put(
        &admin,
        "/schedule",
        json!({ "cells": [{ "employee_id": emp_id, "work_date": "2026-12-07", "value": shift }] }),
    )
    .await;
    let week = app.get(&admin, "/schedule?start=2026-12-09").await.json();
    assert_eq!(week["start"], "2026-12-07");
    assert_eq!(week["rows"][0]["days"][0]["kind"], "shift");
    assert_eq!(week["rows"][0]["days"][1]["kind"], "default");
    assert_eq!(
        week["rows"][0]["days"][6]["kind"], "off",
        "Sunday is off by default"
    );

    let r = app
        .post(&admin, "/schedule/copy", json!({ "start": "2026-12-14" }))
        .await;
    assert_eq!(r.json()["copied"], 1);
    let mine = app.get(&sari, "/me/schedule?start=2026-12-14").await.json();
    assert_eq!(mine["days"][0]["plan"]["shift_name"], "Pagi");
    assert_eq!(
        app.post(
            &admin,
            "/shifts",
            json!({ "name": "X", "start_min": 60, "end_min": 60 })
        )
        .await
        .json()["error"]["field"],
        "end_min"
    );
}

#[tokio::test]
async fn photos_are_deleted_after_retention() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (_, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let r = clock(&app, &sari, "in", "-6.2", "106.8").await;
    let id = r.json()["record"]["id"].as_i64().unwrap();
    app.patch(
        &admin,
        "/settings/business",
        json!({ "photo_retention_days": 30 }),
    )
    .await;
    app.clock.set(wib(29, 9, 0));
    assert_eq!(
        haily::routes::attendance::purge_photos(&app.state)
            .await
            .unwrap(),
        0
    );
    app.clock.set(wib(31, 9, 0));
    assert_eq!(
        haily::routes::attendance::purge_photos(&app.state)
            .await
            .unwrap(),
        1
    );
    let p = app
        .get(&admin, &format!("/attendance/records/{id}/photo/in"))
        .await;
    assert_eq!(p.code(), "attendance.photo_deleted");
}

#[tokio::test]
async fn monthly_export_is_xlsx() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let r = app.get(&admin, "/attendance/export?month=2026-12").await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(
        r.headers["content-type"]
            .to_str()
            .unwrap()
            .contains("spreadsheetml")
    );
    assert_eq!(&r.body[..2], b"PK");
}

#[tokio::test]
async fn employee_can_explain_a_clock_in_and_admins_see_it() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (_, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let (_, budi) = app.add_employee(&admin, loc, "Budi", "081377778888").await;
    let r = clock(&app, &sari, "in", "-6.3", "106.9").await;
    let id = r.json()["record"]["id"].as_i64().unwrap();

    let note = json!({ "record_id": id, "action": "in", "note": "Antar barang ke gudang" });
    // Someone else's record looks like it doesn't exist; clock-out hasn't happened yet.
    assert_eq!(
        app.post(&budi, "/me/clock/note", note.clone()).await.status,
        StatusCode::NOT_FOUND
    );
    let out = json!({ "record_id": id, "action": "out", "note": "x" });
    assert_eq!(
        app.post(&sari, "/me/clock/note", out).await.code(),
        "attendance.not_clocked_in"
    );
    let blank = json!({ "record_id": id, "action": "in", "note": " " });
    assert_eq!(
        app.post(&sari, "/me/clock/note", blank).await.code(),
        "validation.required"
    );

    let r = app.post(&sari, "/me/clock/note", note).await;
    assert_eq!(r.status, StatusCode::OK);
    let r = app.get(&admin, &format!("/attendance/records/{id}")).await;
    assert_eq!(r.json()["record"]["in_note"], "Antar barang ke gudang");
}

#[tokio::test]
async fn a_double_tap_records_one_clock_in() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (_, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    app.clock.set(wib(0, 7, 55));
    let first = clock(&app, &sari, "in", "-6.2", "106.8");
    let second = clock(&app, &sari, "in", "-6.2", "106.8");
    let (a, b) = tokio::join!(first, second);
    let mut statuses = [a.status, b.status];
    statuses.sort();
    assert_eq!(statuses, [StatusCode::OK, StatusCode::CONFLICT]);
    // The losing request's selfie is not left behind.
    let photos = walk(&app.state.photos_dir());
    assert_eq!(photos, 1);

    let (a, b) = tokio::join!(
        clock(&app, &sari, "out", "-6.2", "106.8"),
        clock(&app, &sari, "out", "-6.2", "106.8")
    );
    let mut statuses = [a.status, b.status];
    statuses.sort();
    assert_eq!(statuses, [StatusCode::OK, StatusCode::CONFLICT]);
    assert_eq!(walk(&app.state.photos_dir()), 2);
}

fn walk(dir: &std::path::Path) -> usize {
    std::fs::read_dir(dir).map_or(0, |rd| {
        rd.flatten()
            .map(|e| {
                if e.path().is_dir() {
                    walk(&e.path())
                } else {
                    1
                }
            })
            .sum()
    })
}

#[tokio::test]
async fn employees_cannot_open_each_others_selfies() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (_, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let (_, joko) = app.add_employee(&admin, loc, "Joko", "081377778888").await;
    let r = clock(&app, &sari, "in", "-6.2", "106.8").await;
    let id = r.json()["record"]["id"].as_i64().unwrap();
    let path = format!("/attendance/records/{id}/photo/in");
    assert_eq!(app.get(&joko, &path).await.status, StatusCode::FORBIDDEN);
    assert_eq!(app.get(&sari, &path).await.status, StatusCode::OK);
    assert_eq!(app.get(&admin, &path).await.status, StatusCode::OK);
}

fn day_of(month: &serde_json::Value, date: &str) -> serde_json::Value {
    month["days"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["date"] == date)
        .unwrap()
        .clone()
}

#[tokio::test]
async fn holiday_is_off_not_absent() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (emp_id, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let r = app
        .post(
            &admin,
            "/settings/holidays",
            json!({ "date": "2026-12-09", "name": "Libur uji" }),
        )
        .await;
    assert_eq!(
        r.status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&r.body)
    );
    app.clock.set(wib(3, 18, 0));

    let month = app.get(&sari, "/me/attendance?month=2026-12").await.json();
    let day9 = day_of(&month, "2026-12-09");
    assert_eq!(day9["status"], "off");
    assert_eq!(day9["plan"]["kind"], "holiday");
    assert_eq!(day9["plan"]["holiday"], "Libur uji");
    assert_eq!(
        month["counts"]["absent"], 3,
        "Mon, Tue and Thu passed without clock-in"
    );
    assert_eq!(
        month["counts"]["off"], 4,
        "Sundays 13, 20, 27 and the holiday"
    );

    assert_eq!(
        app.post(
            &admin,
            "/attendance/alfa",
            json!({ "employee_id": emp_id, "work_date": "2026-12-09" })
        )
        .await
        .code(),
        "attendance.not_scheduled"
    );
    let list = app.get(&sari, "/holidays?year=2026").await.json();
    assert_eq!(list[0]["name"], "Libur uji");
    assert_eq!(list[0]["kind"], "business");
}

#[tokio::test]
async fn holiday_yields_to_assigned_shift() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (emp_id, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    app.post(
        &admin,
        "/settings/holidays",
        json!({ "date": "2026-12-09", "name": "Libur uji" }),
    )
    .await;
    let shift = app
        .post(
            &admin,
            "/shifts",
            json!({ "name": "Pagi", "start_min": 480, "end_min": 1020 }),
        )
        .await
        .json()["id"]
        .as_i64()
        .unwrap();
    app.put(
        &admin,
        "/schedule",
        json!({ "cells": [{ "employee_id": emp_id, "work_date": "2026-12-09", "value": shift }] }),
    )
    .await;
    app.clock.set(wib(3, 18, 0));
    let month = app.get(&sari, "/me/attendance?month=2026-12").await.json();
    let day9 = day_of(&month, "2026-12-09");
    assert_eq!(day9["plan"]["kind"], "shift");
    assert_eq!(day9["status"], "absent");
}

#[tokio::test]
async fn unobserved_holiday_is_a_workday() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (_, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let id = app
        .post(
            &admin,
            "/settings/holidays",
            json!({ "date": "2026-12-09", "name": "Cuti bersama uji" }),
        )
        .await
        .json()["id"]
        .as_i64()
        .unwrap();
    let r = app
        .patch(
            &admin,
            &format!("/settings/holidays/{id}"),
            json!({ "observed": false }),
        )
        .await;
    assert_eq!(r.status, StatusCode::OK);
    app.clock.set(wib(3, 18, 0));
    let month = app.get(&sari, "/me/attendance?month=2026-12").await.json();
    assert_eq!(day_of(&month, "2026-12-09")["status"], "absent");
}

#[tokio::test]
async fn location_holiday_applies_only_there() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let other = app
        .post(
            &admin,
            "/settings/locations",
            json!({ "name": "Cabang", "lat": -6.3, "lng": 106.9, "radius_m": 100 }),
        )
        .await
        .json()["id"]
        .as_i64()
        .unwrap();
    let (_, sari) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    app.post(
        &admin,
        "/settings/holidays",
        json!({ "date": "2026-12-09", "name": "Tutup cabang", "location_id": other }),
    )
    .await;
    app.clock.set(wib(3, 18, 0));
    let month = app.get(&sari, "/me/attendance?month=2026-12").await.json();
    assert_eq!(day_of(&month, "2026-12-09")["status"], "absent");
}

#[tokio::test]
async fn fill_adds_builtin_holidays_once() {
    let app = TestApp::new().await;
    let (admin, _) = app.setup_with_location().await;
    let r = app
        .post(&admin, "/settings/holidays/fill", json!({ "year": 2026 }))
        .await;
    assert_eq!(
        r.status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&r.body)
    );
    assert!(r.json()["added"].as_i64().unwrap() > 10);
    let list = app.get(&admin, "/holidays?year=2026").await.json();
    let natal = |name: &str| {
        list.as_array()
            .unwrap()
            .iter()
            .find(|h| h["name"] == name)
            .unwrap()
            .clone()
    };
    assert_eq!(natal("Hari Raya Natal")["observed"], true);
    assert_eq!(natal("Cuti bersama Natal")["observed"], false);
    let again = app
        .post(&admin, "/settings/holidays/fill", json!({ "year": 2026 }))
        .await;
    assert_eq!(again.json()["added"], 0);
    assert_eq!(
        app.post(&admin, "/settings/holidays/fill", json!({ "year": 2031 }))
            .await
            .code(),
        "holidays.unknown_year"
    );
}
