//! Business settings: profile and attendance rules, locations, work hours,
//! leave types, reimbursement categories, admins.

use axum::extract::{Multipart, Path, State};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::AppState;
use crate::activity;
use crate::auth::{AdminUser, CurrentUser};
use crate::error::{ApiError, ApiResult};
use crate::extract::{JsonBody, optional_text, required_text};
use crate::files;
use crate::routes::public::logo_url;
use crate::routes::setup::complete_step;
use crate::routes::{Business, bool_i, business, ok};
use crate::timeutil::{TIMEZONES, fmt_ts};

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/settings/business",
            get(get_business).patch(patch_business),
        )
        .route(
            "/settings/business/logo",
            post(upload_logo).delete(delete_logo),
        )
        .route("/locations", get(list_locations))
        .route("/settings/locations", post(create_location))
        .route(
            "/settings/locations/{id}",
            patch(update_location).delete(delete_location),
        )
        .route("/work-hours", get(get_work_hours))
        .route("/settings/work-hours", axum::routing::put(put_work_hours))
        .route("/leave-types", get(list_leave_types))
        .route("/settings/leave-types", post(create_leave_type))
        .route("/settings/leave-types/{id}", patch(update_leave_type))
        .route("/reimbursement-categories", get(list_categories))
        .route("/settings/reimbursement-categories", post(create_category))
        .route(
            "/settings/reimbursement-categories/{id}",
            patch(update_category),
        )
        .route("/settings/admins", get(list_admins))
        .route(
            "/settings/admins/{user_id}",
            post(grant_admin).delete(revoke_admin),
        )
}

// ---- Business profile and rules --------------------------------------------

#[derive(Serialize)]
struct BusinessOut {
    #[serde(flatten)]
    business: Business,
    logo_url: Option<String>,
}

async fn get_business(
    State(state): State<AppState>,
    AdminUser(_): AdminUser,
) -> ApiResult<Json<BusinessOut>> {
    let b = business(&state.db).await?;
    Ok(Json(BusinessOut {
        logo_url: logo_url(b.logo_path.as_deref()),
        business: b,
    }))
}

#[derive(Deserialize, Default)]
struct BusinessPatch {
    name: Option<String>,
    timezone: Option<String>,
    locale: Option<String>,
    grace_minutes: Option<i64>,
    gps_accuracy_m: Option<i64>,
    require_selfie: Option<bool>,
    validate_location: Option<bool>,
    photo_retention_days: Option<i64>,
    default_leave_days: Option<i64>,
    update_check: Option<bool>,
}

async fn patch_business(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    JsonBody(p): JsonBody<BusinessPatch>,
) -> ApiResult<Json<BusinessOut>> {
    let mut sets: Vec<(&str, Value)> = Vec::new();
    if let Some(v) = &p.name {
        sets.push(("name", json!(required_text(v, "name", 100)?)));
    }
    if let Some(v) = &p.timezone {
        if !TIMEZONES.contains(&v.as_str()) {
            return Err(ApiError::invalid("timezone"));
        }
        sets.push(("timezone", json!(v)));
    }
    if let Some(v) = &p.locale {
        if !matches!(v.as_str(), "id" | "en") {
            return Err(ApiError::invalid("locale"));
        }
        sets.push(("locale", json!(v)));
    }
    if let Some(v) = p.grace_minutes {
        if !(0..=240).contains(&v) {
            return Err(ApiError::invalid("grace_minutes"));
        }
        sets.push(("grace_minutes", json!(v)));
    }
    if let Some(v) = p.gps_accuracy_m {
        if !(10..=5000).contains(&v) {
            return Err(ApiError::invalid("gps_accuracy_m"));
        }
        sets.push(("gps_accuracy_m", json!(v)));
    }
    if let Some(v) = p.require_selfie {
        sets.push(("require_selfie", json!(bool_i(v))));
    }
    if let Some(v) = p.validate_location {
        sets.push(("validate_location", json!(bool_i(v))));
    }
    if let Some(v) = p.photo_retention_days {
        if !matches!(v, 0 | 30 | 90) {
            return Err(ApiError::invalid("photo_retention_days"));
        }
        sets.push(("photo_retention_days", json!(v)));
    }
    if let Some(v) = p.default_leave_days {
        if !(0..=365).contains(&v) {
            return Err(ApiError::invalid("default_leave_days"));
        }
        sets.push(("default_leave_days", json!(v)));
    }
    if let Some(v) = p.update_check {
        sets.push(("update_check", json!(bool_i(v))));
    }
    if !sets.is_empty() {
        let now = state.clock.now();
        let mut tx = state.db.begin().await?;
        for (col, val) in &sets {
            let q = format!("UPDATE business SET {col} = ? WHERE id = 1");
            // Column names come from the fixed list above, never from input.
            let q = sqlx::query(sqlx::AssertSqlSafe(q));
            let q = match val {
                Value::String(s) => q.bind(s.clone()),
                Value::Number(n) => q.bind(n.as_i64().unwrap_or_default()),
                _ => q,
            };
            q.execute(&mut *tx).await?;
        }
        if p.default_leave_days.is_some() {
            complete_step(&mut tx, "leave").await?;
        }
        let changed: serde_json::Map<String, Value> =
            sets.into_iter().map(|(k, v)| (k.to_string(), v)).collect();
        activity::log(
            &mut tx,
            now,
            Some(admin.id),
            "settings.updated",
            None,
            Value::Object(changed),
        )
        .await?;
        tx.commit().await?;
    }
    get_business(State(state), AdminUser(admin)).await
}

async fn upload_logo(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    mp: Multipart,
) -> ApiResult<Json<BusinessOut>> {
    let form = files::read_form(mp, files::MAX_PHOTO).await?;
    let file = form.file.ok_or(ApiError::required("file"))?;
    if !file.kind.is_image() {
        return Err(ApiError::validation("file", "upload.bad_type"));
    }
    let jpeg = tokio::task::spawn_blocking(move || files::reencode_jpeg(&file.bytes, 512, 90))
        .await
        .map_err(|_| ApiError::internal())??;
    let rel = files::store(&state.files_dir(), "logo", "jpg", &jpeg).await?;
    let old: Option<String> = sqlx::query_scalar("SELECT logo_path FROM business WHERE id = 1")
        .fetch_one(&state.db)
        .await?;
    sqlx::query("UPDATE business SET logo_path = ? WHERE id = 1")
        .bind(&rel)
        .execute(&state.db)
        .await?;
    files::remove(&state.files_dir(), old.as_deref()).await;
    let mut conn = state.db.acquire().await?;
    activity::log(
        &mut conn,
        state.clock.now(),
        Some(admin.id),
        "settings.logo",
        None,
        json!({}),
    )
    .await?;
    drop(conn);
    get_business(State(state), AdminUser(admin)).await
}

async fn delete_logo(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
) -> ApiResult<Json<BusinessOut>> {
    let old: Option<String> = sqlx::query_scalar("SELECT logo_path FROM business WHERE id = 1")
        .fetch_one(&state.db)
        .await?;
    sqlx::query("UPDATE business SET logo_path = NULL WHERE id = 1")
        .execute(&state.db)
        .await?;
    files::remove(&state.files_dir(), old.as_deref()).await;
    get_business(State(state), AdminUser(admin)).await
}

// ---- Locations --------------------------------------------------------------

#[derive(Serialize, sqlx::FromRow)]
pub struct Location {
    pub id: i64,
    pub name: String,
    pub address: String,
    pub lat: Option<f64>,
    pub lng: Option<f64>,
    pub radius_m: i64,
    pub employee_count: i64,
}

async fn list_locations(
    State(state): State<AppState>,
    _user: CurrentUser,
) -> ApiResult<Json<Vec<Location>>> {
    let rows = sqlx::query_as::<_, Location>(
        "SELECT l.id, l.name, l.address, l.lat, l.lng, l.radius_m,
                (SELECT count(*) FROM employees e WHERE e.location_id = l.id AND e.active = 1) AS employee_count
         FROM locations l WHERE l.active = 1 ORDER BY l.id",
    )
    .fetch_all(&state.db)
    .await?;
    Ok(Json(rows))
}

#[derive(Deserialize)]
struct LocationBody {
    name: String,
    address: Option<String>,
    lat: Option<f64>,
    lng: Option<f64>,
    radius_m: Option<i64>,
}

fn check_location(b: &LocationBody) -> ApiResult<(String, String, i64)> {
    let name = required_text(&b.name, "name", 80)?;
    let address = optional_text(b.address.as_deref(), "address", 300)?.unwrap_or_default();
    if b.lat.is_some_and(|v| !(-90.0..=90.0).contains(&v)) {
        return Err(ApiError::invalid("lat"));
    }
    if b.lng.is_some_and(|v| !(-180.0..=180.0).contains(&v)) {
        return Err(ApiError::invalid("lng"));
    }
    let radius = b.radius_m.unwrap_or(100);
    if !(10..=10_000).contains(&radius) {
        return Err(ApiError::invalid("radius_m"));
    }
    Ok((name, address, radius))
}

async fn create_location(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    JsonBody(b): JsonBody<LocationBody>,
) -> ApiResult<Json<Value>> {
    let (name, address, radius) = check_location(&b)?;
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO locations (name, address, lat, lng, radius_m, created_at) VALUES (?, ?, ?, ?, ?, ?) RETURNING id",
    )
    .bind(&name)
    .bind(address)
    .bind(b.lat)
    .bind(b.lng)
    .bind(radius)
    .bind(fmt_ts(now))
    .fetch_one(&mut *tx)
    .await?;
    complete_step(&mut tx, "location").await?;
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "location.created",
        Some(("location", id)),
        json!({ "name": name }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "id": id })))
}

async fn update_location(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<i64>,
    JsonBody(b): JsonBody<LocationBody>,
) -> ApiResult<Json<Value>> {
    let (name, address, radius) = check_location(&b)?;
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    let r = sqlx::query("UPDATE locations SET name = ?, address = ?, lat = ?, lng = ?, radius_m = ? WHERE id = ? AND active = 1")
        .bind(&name)
        .bind(address)
        .bind(b.lat)
        .bind(b.lng)
        .bind(radius)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    if r.rows_affected() == 0 {
        return Err(ApiError::not_found());
    }
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "location.updated",
        Some(("location", id)),
        json!({ "name": name }),
    )
    .await?;
    tx.commit().await?;
    Ok(ok())
}

async fn delete_location(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let employees: i64 =
        sqlx::query_scalar("SELECT count(*) FROM employees WHERE location_id = ? AND active = 1")
            .bind(id)
            .fetch_one(&state.db)
            .await?;
    if employees > 0 {
        return Err(ApiError::conflict("location.has_employees"));
    }
    let active: i64 = sqlx::query_scalar("SELECT count(*) FROM locations WHERE active = 1")
        .fetch_one(&state.db)
        .await?;
    if active <= 1 {
        return Err(ApiError::conflict("location.last"));
    }
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    sqlx::query("UPDATE locations SET active = 0 WHERE id = ?")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "location.deleted",
        Some(("location", id)),
        json!({}),
    )
    .await?;
    tx.commit().await?;
    Ok(ok())
}

// ---- Work hours -------------------------------------------------------------

#[derive(Serialize, Deserialize, sqlx::FromRow, Clone, Debug)]
pub struct WorkDay {
    pub weekday: i64,
    pub is_workday: bool,
    pub start_min: i64,
    pub end_min: i64,
}

pub async fn work_hours(db: &sqlx::SqlitePool) -> ApiResult<Vec<WorkDay>> {
    Ok(sqlx::query_as::<_, WorkDay>(
        "SELECT weekday, is_workday, start_min, end_min FROM work_hours ORDER BY weekday",
    )
    .fetch_all(db)
    .await?)
}

async fn get_work_hours(
    State(state): State<AppState>,
    _user: CurrentUser,
) -> ApiResult<Json<Vec<WorkDay>>> {
    Ok(Json(work_hours(&state.db).await?))
}

async fn put_work_hours(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    JsonBody(days): JsonBody<Vec<WorkDay>>,
) -> ApiResult<Json<Vec<WorkDay>>> {
    if days.len() != 7 {
        return Err(ApiError::invalid("days"));
    }
    for d in &days {
        if !(1..=7).contains(&d.weekday)
            || !(0..1440).contains(&d.start_min)
            || !(0..1440).contains(&d.end_min)
        {
            return Err(ApiError::invalid("days"));
        }
        if d.is_workday && d.start_min == d.end_min {
            return Err(ApiError::validation("days", "work_hours.same_start_end"));
        }
    }
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    for d in &days {
        sqlx::query(
            "UPDATE work_hours SET is_workday = ?, start_min = ?, end_min = ? WHERE weekday = ?",
        )
        .bind(bool_i(d.is_workday))
        .bind(d.start_min)
        .bind(d.end_min)
        .bind(d.weekday)
        .execute(&mut *tx)
        .await?;
    }
    complete_step(&mut tx, "hours").await?;
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "settings.work_hours",
        None,
        json!({ "days": days }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(work_hours(&state.db).await?))
}

// ---- Leave types and reimbursement categories ------------------------------

#[derive(Serialize, sqlx::FromRow)]
pub struct LeaveType {
    pub id: i64,
    pub code: Option<String>,
    pub name: String,
    pub category: String,
    pub deducts_quota: bool,
    pub needs_attachment: bool,
    pub active: bool,
}

async fn list_leave_types(
    State(state): State<AppState>,
    _user: CurrentUser,
) -> ApiResult<Json<Vec<LeaveType>>> {
    Ok(Json(
        sqlx::query_as::<_, LeaveType>(
            "SELECT id, code, name, category, deducts_quota, needs_attachment, active FROM leave_types ORDER BY sort, id",
        )
        .fetch_all(&state.db)
        .await?,
    ))
}

#[derive(Deserialize)]
struct LeaveTypeBody {
    name: Option<String>,
    category: Option<String>,
    deducts_quota: Option<bool>,
    needs_attachment: Option<bool>,
    active: Option<bool>,
}

async fn create_leave_type(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    JsonBody(b): JsonBody<LeaveTypeBody>,
) -> ApiResult<Json<Value>> {
    let name = required_text(b.name.as_deref().unwrap_or_default(), "name", 60)?;
    let category = b.category.unwrap_or_else(|| "leave".into());
    if !matches!(category.as_str(), "leave" | "permit" | "sick") {
        return Err(ApiError::invalid("category"));
    }
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO leave_types (name, category, deducts_quota, needs_attachment, sort)
         VALUES (?, ?, ?, ?, (SELECT coalesce(max(sort), 0) + 1 FROM leave_types)) RETURNING id",
    )
    .bind(&name)
    .bind(&category)
    .bind(bool_i(b.deducts_quota.unwrap_or(false)))
    .bind(bool_i(b.needs_attachment.unwrap_or(false)))
    .fetch_one(&mut *tx)
    .await?;
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "settings.leave_type_created",
        Some(("leave_type", id)),
        json!({ "name": name }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "id": id })))
}

async fn update_leave_type(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<i64>,
    JsonBody(b): JsonBody<LeaveTypeBody>,
) -> ApiResult<Json<Value>> {
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    if let Some(name) = &b.name {
        let name = required_text(name, "name", 60)?;
        sqlx::query("UPDATE leave_types SET name = ? WHERE id = ? AND code IS NULL")
            .bind(name)
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    if let Some(v) = b.deducts_quota {
        sqlx::query("UPDATE leave_types SET deducts_quota = ? WHERE id = ?")
            .bind(bool_i(v))
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    if let Some(v) = b.needs_attachment {
        sqlx::query("UPDATE leave_types SET needs_attachment = ? WHERE id = ?")
            .bind(bool_i(v))
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    if let Some(v) = b.active {
        sqlx::query("UPDATE leave_types SET active = ? WHERE id = ?")
            .bind(bool_i(v))
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "settings.leave_type_updated",
        Some(("leave_type", id)),
        json!({}),
    )
    .await?;
    tx.commit().await?;
    Ok(ok())
}

#[derive(Serialize, sqlx::FromRow)]
pub struct Category {
    pub id: i64,
    pub code: Option<String>,
    pub name: String,
    pub active: bool,
}

async fn list_categories(
    State(state): State<AppState>,
    _user: CurrentUser,
) -> ApiResult<Json<Vec<Category>>> {
    Ok(Json(
        sqlx::query_as::<_, Category>(
            "SELECT id, code, name, active FROM reimbursement_categories ORDER BY sort, id",
        )
        .fetch_all(&state.db)
        .await?,
    ))
}

#[derive(Deserialize)]
struct CategoryBody {
    name: Option<String>,
    active: Option<bool>,
}

async fn create_category(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    JsonBody(b): JsonBody<CategoryBody>,
) -> ApiResult<Json<Value>> {
    let name = required_text(b.name.as_deref().unwrap_or_default(), "name", 60)?;
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO reimbursement_categories (name, sort) VALUES (?, (SELECT coalesce(max(sort), 0) + 1 FROM reimbursement_categories)) RETURNING id",
    )
    .bind(&name)
    .fetch_one(&mut *tx)
    .await?;
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "settings.category_created",
        Some(("category", id)),
        json!({ "name": name }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "id": id })))
}

async fn update_category(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<i64>,
    JsonBody(b): JsonBody<CategoryBody>,
) -> ApiResult<Json<Value>> {
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    if let Some(name) = &b.name {
        let name = required_text(name, "name", 60)?;
        sqlx::query("UPDATE reimbursement_categories SET name = ? WHERE id = ? AND code IS NULL")
            .bind(name)
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    if let Some(v) = b.active {
        sqlx::query("UPDATE reimbursement_categories SET active = ? WHERE id = ?")
            .bind(bool_i(v))
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "settings.category_updated",
        Some(("category", id)),
        json!({}),
    )
    .await?;
    tx.commit().await?;
    Ok(ok())
}

// ---- Admins -----------------------------------------------------------------

#[derive(Serialize, sqlx::FromRow)]
struct AdminRow {
    id: i64,
    name: String,
    phone: Option<String>,
    email: Option<String>,
    is_admin: bool,
    is_owner: bool,
    employee_id: Option<i64>,
    position: Option<String>,
    /// When the user became Admin: the last grant in the log, else account creation (owner).
    admin_since: Option<String>,
}

async fn list_admins(
    State(state): State<AppState>,
    AdminUser(_): AdminUser,
) -> ApiResult<Json<Vec<AdminRow>>> {
    // Admins first, then active employees who could be made admin.
    Ok(Json(
        sqlx::query_as::<_, AdminRow>(
            "SELECT u.id, u.name, u.phone, u.email, u.is_admin, u.is_owner, e.id AS employee_id, e.position,
                    CASE WHEN u.is_admin = 1 THEN COALESCE(
                        (SELECT MAX(a.at) FROM activity_log a
                         WHERE a.action = 'admin.granted' AND a.target_type = 'user' AND a.target_id = u.id),
                        u.created_at) END AS admin_since
             FROM users u LEFT JOIN employees e ON e.user_id = u.id
             WHERE u.active = 1 AND (u.is_admin = 1 OR e.active = 1)
             ORDER BY u.is_admin DESC, u.is_owner DESC, u.name",
        )
        .fetch_all(&state.db)
        .await?,
    ))
}

async fn grant_admin(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(user_id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    let r = sqlx::query("UPDATE users SET is_admin = 1 WHERE id = ? AND active = 1")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    if r.rows_affected() == 0 {
        return Err(ApiError::not_found());
    }
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "admin.granted",
        Some(("user", user_id)),
        json!({}),
    )
    .await?;
    activity::notify(&mut tx, now, user_id, "admin_granted", json!({}), Some("/")).await?;
    tx.commit().await?;
    Ok(ok())
}

async fn revoke_admin(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(user_id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let owner: Option<i64> = sqlx::query_scalar("SELECT is_owner FROM users WHERE id = ?")
        .bind(user_id)
        .fetch_optional(&state.db)
        .await?;
    match owner {
        None => return Err(ApiError::not_found()),
        Some(1) => return Err(ApiError::conflict("admin.owner_cannot_be_revoked")),
        _ => {}
    }
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    sqlx::query("UPDATE users SET is_admin = 0 WHERE id = ?")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "admin.revoked",
        Some(("user", user_id)),
        json!({}),
    )
    .await?;
    tx.commit().await?;
    Ok(ok())
}
