//! M1/M2 flows: setup, sign-in, CSRF, invites, password reset, permissions, employees.

mod common;

use axum::http::StatusCode;
use common::{Auth, TestApp, cookie_from, png};
use serde_json::json;
use time::Duration;

#[tokio::test]
async fn public_info_reports_setup_needed_then_done() {
    let app = TestApp::new().await;
    let r = app.get(&Auth::default(), "/public/info").await;
    assert_eq!(r.json()["needs_setup"], true);
    app.setup().await;
    let r = app.get(&Auth::default(), "/public/info").await;
    assert_eq!(r.json()["needs_setup"], false);
    assert_eq!(r.json()["name"], "Kopi Senja");
}

#[tokio::test]
async fn setup_only_runs_once() {
    let app = TestApp::new().await;
    app.setup().await;
    let r = app
        .post(&Auth::default(), "/setup", json!({ "business_name": "X", "admin_name": "Y", "login": "08123456789", "password": "rahasia123" }))
        .await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(r.code(), "setup.already_done");
}

#[tokio::test]
async fn setup_validates_fields_with_codes() {
    let app = TestApp::new().await;
    let r = app
        .post(&Auth::default(), "/setup", json!({ "business_name": " ", "admin_name": "Y", "login": "08123456789", "password": "rahasia123" }))
        .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(r.json()["error"]["field"], "business_name");
    let r = app
        .post(&Auth::default(), "/setup", json!({ "business_name": "A", "admin_name": "Y", "login": "08123456789", "password": "short" }))
        .await;
    assert_eq!(r.code(), "auth.password_too_short");
}

#[tokio::test]
async fn login_with_phone_in_any_format_sets_cookie_and_csrf_is_enforced() {
    let app = TestApp::new().await;
    app.setup().await;
    let r = app
        .post(
            &Auth::default(),
            "/auth/login",
            json!({ "login": "+62 812 1111 2222", "password": "rahasia123" }),
        )
        .await;
    assert_eq!(r.status, StatusCode::OK);
    let set_cookie = r.headers["set-cookie"].to_str().unwrap().to_string();
    assert!(set_cookie.contains("HttpOnly"));
    assert!(set_cookie.contains("SameSite=Lax"));
    let cookie = cookie_from(&r).unwrap();
    let mut auth = Auth {
        cookie: Some(cookie),
        ..Default::default()
    };

    // Reading works without the CSRF header.
    let r = app.get(&auth, "/session").await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.json()["user"]["is_admin"], true);

    // Changing state needs it.
    let r = app
        .patch(&auth, "/account", json!({ "theme": "dark" }))
        .await;
    assert_eq!(r.status, StatusCode::FORBIDDEN);
    assert_eq!(r.code(), "auth.csrf");
    auth.csrf = true;
    let r = app
        .patch(
            &auth,
            "/account",
            json!({ "theme": "dark", "locale": "en" }),
        )
        .await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.json()["user"]["theme"], "dark");
    assert_eq!(r.json()["user"]["locale"], "en");

    // Logout ends the session.
    let r = app.post(&auth, "/auth/logout", json!({})).await;
    assert_eq!(r.status, StatusCode::OK);
    let r = app.get(&auth, "/session").await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn wrong_password_is_rate_limited() {
    let app = TestApp::new().await;
    app.setup().await;
    for _ in 0..10 {
        let r = app
            .post(
                &Auth::default(),
                "/auth/login",
                json!({ "login": "081211112222", "password": "salah-salah" }),
            )
            .await;
        assert_eq!(r.code(), "auth.invalid_credentials");
    }
    let r = app
        .post(
            &Auth::default(),
            "/auth/login",
            json!({ "login": "081211112222", "password": "rahasia123" }),
        )
        .await;
    assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(r.code(), "auth.rate_limited");
}

#[tokio::test]
async fn setup_steps_progress() {
    let app = TestApp::new().await;
    let admin = app.setup().await;
    let r = app.get(&admin, "/session").await;
    assert_eq!(r.json()["setup"]["done"], 2);
    assert_eq!(r.json()["setup"]["complete"], false);
    app.post(
        &admin,
        "/settings/locations",
        json!({ "name": "Toko", "radius_m": 100 }),
    )
    .await;
    let r = app.post(&admin, "/setup/steps/hours/skip", json!({})).await;
    assert_eq!(r.status, StatusCode::OK);
    let steps = r.json()["steps"].clone();
    assert!(
        steps
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["key"] == "hours" && s["state"] == "skipped")
    );
    assert!(
        steps
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["key"] == "location" && s["state"] == "done")
    );
}

#[tokio::test]
async fn invite_link_activates_employee_once() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let r = app
        .post(&admin, "/employees", json!({ "name": "Sari", "phone": "0813-5555-6666", "position": "Kasir", "location_id": loc }))
        .await;
    assert_eq!(r.status, StatusCode::OK);
    let path = r.json()["invite"]["path"].as_str().unwrap().to_string();
    assert!(path.starts_with("/i/"));
    let token = path.trim_start_matches("/i/").to_string();

    let r = app.get(&Auth::default(), &format!("/links/{token}")).await;
    assert_eq!(r.json()["name"], "Sari");
    assert_eq!(r.json()["kind"], "invite");

    let r = app
        .post(
            &Auth::default(),
            &format!("/links/{token}"),
            json!({ "password": "sari12345", "client": "app" }),
        )
        .await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.json()["user"]["is_admin"], false);
    assert!(r.json()["user"]["employee_id"].is_i64());

    let r = app
        .post(
            &Auth::default(),
            &format!("/links/{token}"),
            json!({ "password": "sari12345" }),
        )
        .await;
    assert_eq!(r.code(), "link.used");

    // She can now sign in with the phone number.
    let r = app
        .post(
            &Auth::default(),
            "/auth/login",
            json!({ "login": "6281355556666", "password": "sari12345" }),
        )
        .await;
    assert_eq!(r.status, StatusCode::OK);
}

#[tokio::test]
async fn invite_link_expires_after_seven_days() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let r = app.post(&admin, "/employees", json!({ "name": "Sari", "phone": "081355556666", "position": "Kasir", "location_id": loc })).await;
    let token = r.json()["invite"]["path"]
        .as_str()
        .unwrap()
        .trim_start_matches("/i/")
        .to_string();
    assert_eq!(
        app.get(&admin, "/employees").await.json()[0]["invite_pending"],
        true
    );
    app.clock.set(common::START + Duration::days(8));
    let r = app.get(&Auth::default(), &format!("/links/{token}")).await;
    assert_eq!(r.code(), "link.expired");
    // An expired invite shows as "not invited" until the admin makes a new link.
    assert_eq!(
        app.get(&admin, "/employees").await.json()[0]["invite_pending"],
        false
    );
}

#[tokio::test]
async fn reset_link_replaces_password_and_signs_out_devices() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (emp_id, emp) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let detail = app
        .get(&admin, &format!("/employees/{emp_id}"))
        .await
        .json();
    let user_id = detail["user_id"].as_i64().unwrap();

    let r = app
        .post(
            &admin,
            &format!("/users/{user_id}/links"),
            json!({ "kind": "reset" }),
        )
        .await;
    assert_eq!(r.status, StatusCode::OK);
    let token = r.json()["path"]
        .as_str()
        .unwrap()
        .trim_start_matches("/r/")
        .to_string();
    let r = app
        .post(
            &Auth::default(),
            &format!("/links/{token}"),
            json!({ "password": "baru123456" }),
        )
        .await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(cookie_from(&r).is_some());

    // The old device session is gone.
    assert_eq!(
        app.get(&emp, "/session").await.status,
        StatusCode::UNAUTHORIZED
    );
    let r = app
        .post(
            &Auth::default(),
            "/auth/login",
            json!({ "login": "081355556666", "password": "baru123456" }),
        )
        .await;
    assert_eq!(r.status, StatusCode::OK);
}

#[tokio::test]
async fn employees_cannot_use_admin_endpoints() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (emp_id, emp) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let (other_id, _) = app.add_employee(&admin, loc, "Joko", "081377778888").await;

    assert_eq!(
        app.get(&emp, "/employees").await.status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        app.post(&emp, "/settings/locations", json!({ "name": "X" }))
            .await
            .status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        app.patch(
            &emp,
            &format!("/employees/{emp_id}"),
            json!({ "position": "Boss" })
        )
        .await
        .status,
        StatusCode::FORBIDDEN
    );
    // Own profile yes, someone else's no.
    assert_eq!(
        app.get(&emp, &format!("/employees/{emp_id}")).await.status,
        StatusCode::OK
    );
    assert_eq!(
        app.get(&emp, &format!("/employees/{other_id}"))
            .await
            .status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        app.get(&Auth::default(), "/employees").await.status,
        StatusCode::UNAUTHORIZED
    );
}

#[tokio::test]
async fn employee_list_filters_and_search() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    app.add_employee(&admin, loc, "Sari Dewi", "081355556666")
        .await;
    let (joko, _) = app.add_employee(&admin, loc, "Joko", "081377778888").await;
    let r = app.get(&admin, "/employees?q=sari").await.json();
    assert_eq!(r.as_array().unwrap().len(), 1);
    let r = app.get(&admin, "/employees?q=%25").await.json();
    assert_eq!(r.as_array().unwrap().len(), 0, "LIKE wildcards are escaped");

    let r = app
        .post(
            &admin,
            &format!("/employees/{joko}/deactivate"),
            json!({ "reason": "Resign" }),
        )
        .await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(
        app.get(&admin, "/employees")
            .await
            .json()
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        app.get(&admin, "/employees?status=inactive")
            .await
            .json()
            .as_array()
            .unwrap()
            .len(),
        1
    );
    // A deactivated employee cannot sign in.
    let r = app
        .post(
            &Auth::default(),
            "/auth/login",
            json!({ "login": "081377778888", "password": "karyawan123" }),
        )
        .await;
    assert_eq!(r.code(), "auth.account_inactive");
    // Reactivate.
    app.post(&admin, &format!("/employees/{joko}/reactivate"), json!({}))
        .await;
    assert_eq!(
        app.get(&admin, "/employees")
            .await
            .json()
            .as_array()
            .unwrap()
            .len(),
        2
    );
}

#[tokio::test]
async fn duplicate_phone_is_reported_on_the_field() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let r = app.post(&admin, "/employees", json!({ "name": "Sari 2", "phone": "+6281355556666", "position": "Kasir", "location_id": loc })).await;
    assert_eq!(r.code(), "employee.phone_taken");
    assert_eq!(r.json()["error"]["field"], "phone");
}

#[tokio::test]
async fn owner_can_also_be_an_employee() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let me = app.get(&admin, "/session").await.json();
    let uid = me["user"]["id"].as_i64().unwrap();
    let r = app
        .post(
            &admin,
            "/employees",
            json!({ "user_id": uid, "position": "Pemilik", "location_id": loc }),
        )
        .await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(r.json()["invite"].is_null());
    let me = app.get(&admin, "/session").await.json();
    assert!(me["user"]["employee_id"].is_i64());
    // The owner's own record does not finish setup step 6 (inviting employees).
    let employees = me["setup"]["steps"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["key"] == "employees")
        .unwrap()
        .clone();
    assert_eq!(employees["state"], "todo");
    app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let me = app.get(&admin, "/session").await.json();
    assert!(
        me["setup"]["steps"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["key"] == "employees" && s["state"] == "done")
    );
}

#[tokio::test]
async fn documents_and_warnings() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (emp_id, emp) = app.add_employee(&admin, loc, "Sari", "081355556666").await;

    let r = app
        .upload(
            &admin,
            &format!("/employees/{emp_id}/documents"),
            &[
                ("doc_type", "contract"),
                ("contract_start", "2026-01-05"),
                ("contract_end", "2026-12-31"),
            ],
            Some(("kontrak.png", &png())),
        )
        .await;
    assert_eq!(
        r.status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&r.body)
    );
    let doc_id = r.json()["id"].as_i64().unwrap();
    let docs = app
        .get(&emp, &format!("/employees/{emp_id}/documents"))
        .await
        .json();
    assert_eq!(docs[0]["file_name"], "kontrak.jpg");
    let file = app.get(&emp, &format!("/documents/{doc_id}/file")).await;
    assert_eq!(file.status, StatusCode::OK);
    assert_eq!(
        &file.body[..2],
        &[0xFF, 0xD8],
        "images are re-encoded as JPEG"
    );

    let expiring = app.get(&admin, "/contracts/expiring?days=30").await.json();
    assert_eq!(expiring.as_array().unwrap().len(), 1);

    // Not a real file type.
    let r = app
        .upload(
            &admin,
            &format!("/employees/{emp_id}/documents"),
            &[("doc_type", "other")],
            Some(("x.exe", b"MZ\x90\x00 not allowed")),
        )
        .await;
    assert_eq!(r.code(), "upload.bad_type");

    let r = app
        .upload(
            &admin,
            &format!("/employees/{emp_id}/warnings"),
            &[
                ("level", "1"),
                ("reason", "Terlambat 5 kali"),
                ("issued_on", "2026-12-07"),
            ],
            None,
        )
        .await;
    assert_eq!(
        r.status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&r.body)
    );
    let w = app
        .get(&emp, &format!("/employees/{emp_id}/warnings"))
        .await
        .json();
    assert_eq!(w[0]["valid_until"], "2027-06-07");
    assert_eq!(w[0]["active"], true);
    let list = app.get(&admin, "/employees").await.json();
    let row = list
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["id"] == emp_id)
        .unwrap();
    assert_eq!(row["active_warning"], 1);
    let r = app
        .upload(
            &admin,
            &format!("/employees/{emp_id}/warnings"),
            &[("level", "4"), ("reason", "x")],
            None,
        )
        .await;
    assert_eq!(r.json()["error"]["field"], "level");
}

#[tokio::test]
async fn activity_log_is_append_only() {
    let app = TestApp::new().await;
    app.setup().await;
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM activity_log")
        .fetch_one(&app.state.db)
        .await
        .unwrap();
    assert!(n >= 1);
    assert!(
        sqlx::query("UPDATE activity_log SET action = 'x'")
            .execute(&app.state.db)
            .await
            .is_err()
    );
    assert!(
        sqlx::query("DELETE FROM activity_log")
            .execute(&app.state.db)
            .await
            .is_err()
    );
}

#[tokio::test]
async fn owner_cannot_be_demoted_and_admins_can_be_granted() {
    let app = TestApp::new().await;
    let (admin, loc) = app.setup_with_location().await;
    let (emp_id, emp) = app.add_employee(&admin, loc, "Sari", "081355556666").await;
    let me = app.get(&admin, "/session").await.json();
    let owner_id = me["user"]["id"].as_i64().unwrap();
    assert_eq!(
        app.delete(&admin, &format!("/settings/admins/{owner_id}"))
            .await
            .code(),
        "admin.owner_cannot_be_revoked"
    );
    let uid = app
        .get(&admin, &format!("/employees/{emp_id}"))
        .await
        .json()["user_id"]
        .as_i64()
        .unwrap();
    assert_eq!(
        app.post(&admin, &format!("/settings/admins/{uid}"), json!({}))
            .await
            .status,
        StatusCode::OK
    );
    assert_eq!(app.get(&emp, "/employees").await.status, StatusCode::OK);
    // "Since" column: set for every admin (grant time, or account creation for the owner).
    let rows = app.get(&admin, "/settings/admins").await.json();
    let since = |id: i64| {
        rows.as_array()
            .unwrap()
            .iter()
            .find(|r| r["id"] == id)
            .unwrap()["admin_since"]
            .is_string()
    };
    assert!(since(owner_id) && since(uid));
}

#[tokio::test]
async fn admins_cannot_take_over_other_admins_and_leavers_lose_access() {
    let app = TestApp::new().await;
    let (owner, loc) = app.setup_with_location().await;
    let owner_id = app.get(&owner, "/session").await.json()["user"]["id"]
        .as_i64()
        .unwrap();
    let user_of = |emp_id: i64| {
        let (app, owner) = (&app, &owner);
        async move {
            app.get(owner, &format!("/employees/{emp_id}")).await.json()["user_id"]
                .as_i64()
                .unwrap()
        }
    };
    let (sari_emp, sari) = app.add_employee(&owner, loc, "Sari", "081355556666").await;
    let (joko_emp, joko) = app.add_employee(&owner, loc, "Joko", "081377778888").await;
    let (dewi_emp, _) = app.add_employee(&owner, loc, "Dewi", "081399990000").await;
    let (sari_id, joko_id, dewi_id) = (
        user_of(sari_emp).await,
        user_of(joko_emp).await,
        user_of(dewi_emp).await,
    );
    for uid in [sari_id, joko_id] {
        let r = app
            .post(&owner, &format!("/settings/admins/{uid}"), json!({}))
            .await;
        assert_eq!(r.status, StatusCode::OK);
    }
    let link = |by: &Auth, uid: i64| {
        let (app, by) = (&app, by.clone());
        async move {
            app.post(
                &by,
                &format!("/users/{uid}/links"),
                json!({ "kind": "reset" }),
            )
            .await
            .status
        }
    };
    // A non-owner admin cannot make a password link for the owner or another admin...
    assert_eq!(link(&sari, owner_id).await, StatusCode::FORBIDDEN);
    assert_eq!(link(&sari, joko_id).await, StatusCode::FORBIDDEN);
    // ...but can for themselves and for employees; the owner can for anyone.
    assert_eq!(link(&sari, sari_id).await, StatusCode::OK);
    assert_eq!(link(&sari, dewi_id).await, StatusCode::OK);
    assert_eq!(link(&owner, joko_id).await, StatusCode::OK);

    // An admin who leaves is signed out, cannot sign in, and is no longer admin.
    let r = app
        .post(
            &owner,
            &format!("/employees/{joko_emp}/deactivate"),
            json!({ "reason": "Resign" }),
        )
        .await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(
        app.get(&joko, "/session").await.status,
        StatusCode::UNAUTHORIZED
    );
    let r = app
        .post(
            &Auth::default(),
            "/auth/login",
            json!({ "login": "081377778888", "password": "karyawan123" }),
        )
        .await;
    assert_eq!(r.code(), "auth.account_inactive");
    let is_admin: bool = sqlx::query_scalar("SELECT is_admin FROM users WHERE id = ?")
        .bind(joko_id)
        .fetch_one(&app.state.db)
        .await
        .unwrap();
    assert!(!is_admin);
}
