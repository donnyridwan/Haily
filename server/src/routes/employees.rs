//! Employees: list, add (with invite link), profile, edit, deactivate,
//! photo, documents & contracts, warning letters (SP).

use axum::extract::{Multipart, Path, Query, State};
use axum::response::Response;
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use time::Duration;

use crate::AppState;
use crate::activity;
use crate::auth::{AdminUser, CurrentUser, normalize_email, normalize_phone};
use crate::error::{ApiError, ApiResult};
use crate::extract::{JsonBody, optional_text, required_text};
use crate::files;
use crate::routes::account::{LinkCreated, make_link};
use crate::routes::setup::complete_step;
use crate::routes::{business, ok};
use crate::timeutil::{fmt_date, fmt_ts, local_date, parse_date};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/employees", get(list).post(create))
        .route("/employees/{id}", get(detail).patch(update))
        .route("/employees/{id}/deactivate", post(deactivate))
        .route("/employees/{id}/reactivate", post(reactivate))
        .route("/employees/{id}/offboard", post(offboard))
        .route("/employees/{id}/offboard/cancel", post(cancel_offboard))
        .route("/employees/{id}/photo", get(photo).post(upload_photo))
        .route(
            "/employees/{id}/documents",
            get(list_documents).post(upload_document),
        )
        .route("/documents/{id}", delete(delete_document))
        .route("/documents/{id}/file", get(document_file))
        .route(
            "/employees/{id}/warnings",
            get(list_warnings).post(create_warning),
        )
        .route("/warnings/{id}/file", get(warning_file))
        .route("/contracts/expiring", get(expiring_contracts))
        .route("/employees/probation-ending", get(probation_ending))
}

pub const EMPLOYMENT_TYPES: [&str; 4] = ["permanent", "contract", "daily", "intern"];
pub const DOC_TYPES: [&str; 6] = [
    "id_card",
    "diploma",
    "contract",
    "family_card",
    "tax_id",
    "other",
];

// ---- List -------------------------------------------------------------------

#[derive(Deserialize, Default)]
struct ListQuery {
    q: Option<String>,
    location_id: Option<i64>,
    employment_type: Option<String>,
    /// `active` (default), `inactive` or `all`
    status: Option<String>,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct EmployeeRow {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub employee_no: Option<String>,
    pub position: String,
    pub location_id: i64,
    pub location_name: String,
    pub employment_type: String,
    pub join_date: String,
    pub active: bool,
    pub has_photo: bool,
    pub has_password: bool,
    pub is_admin: bool,
    pub contract_end: Option<String>,
    /// An unused, unexpired invite link exists ("Undangan terkirim" vs "Belum diundang").
    pub invite_pending: bool,
    /// Highest SP level still valid today, if any.
    pub active_warning: Option<i64>,
}

/// Binds, in order: now (RFC 3339) and today (business date).
const ROW_SELECT: &str = "SELECT e.id, e.user_id, u.name, u.phone, u.email, e.employee_no, e.position,
        e.location_id, l.name AS location_name, e.employment_type, e.join_date, e.active,
        e.photo_path IS NOT NULL AS has_photo, u.password_hash IS NOT NULL AS has_password, u.is_admin,
        (SELECT max(d.contract_end) FROM documents d WHERE d.employee_id = e.id AND d.doc_type = 'contract') AS contract_end,
        EXISTS (SELECT 1 FROM account_links a WHERE a.user_id = e.user_id AND a.kind = 'invite'
                AND a.used_at IS NULL AND a.expires_at > ?) AS invite_pending,
        (SELECT max(w.level) FROM warnings w WHERE w.employee_id = e.id AND w.valid_until >= ?) AS active_warning
    FROM employees e JOIN users u ON u.id = e.user_id JOIN locations l ON l.id = e.location_id";

async fn list(
    State(state): State<AppState>,
    AdminUser(_): AdminUser,
    Query(q): Query<ListQuery>,
) -> ApiResult<Json<Vec<EmployeeRow>>> {
    let mut sql = format!("{ROW_SELECT} WHERE 1 = 1");
    let status = q.status.as_deref().unwrap_or("active");
    match status {
        "active" => sql.push_str(" AND e.active = 1"),
        "inactive" => sql.push_str(" AND e.active = 0"),
        _ => {}
    }
    if q.location_id.is_some() {
        sql.push_str(" AND e.location_id = ?");
    }
    if q.employment_type.is_some() {
        sql.push_str(" AND e.employment_type = ?");
    }
    let search =
        q.q.as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| {
                format!(
                    "%{}%",
                    s.replace('\\', "\\\\")
                        .replace('%', "\\%")
                        .replace('_', "\\_")
                )
            });
    if search.is_some() {
        sql.push_str(
            " AND (u.name LIKE ?1x ESCAPE '\\' OR e.position LIKE ?1x ESCAPE '\\' OR coalesce(e.employee_no, '') LIKE ?1x ESCAPE '\\' OR coalesce(u.phone, '') LIKE ?1x ESCAPE '\\')",
        );
    }
    sql.push_str(" ORDER BY e.active DESC, u.name COLLATE NOCASE");
    // Positional placeholders: replace the marker with plain `?` repeated per use.
    let sql = sql.replace("?1x", "?");
    let biz = business(&state.db).await?;
    let now = state.clock.now();
    let mut query = sqlx::query_as::<_, EmployeeRow>(sqlx::AssertSqlSafe(sql))
        .bind(fmt_ts(now))
        .bind(fmt_date(local_date(now, &biz.timezone)));
    if let Some(l) = q.location_id {
        query = query.bind(l);
    }
    if let Some(t) = &q.employment_type {
        query = query.bind(t.clone());
    }
    if let Some(s) = &search {
        for _ in 0..4 {
            query = query.bind(s.clone());
        }
    }
    Ok(Json(query.fetch_all(&state.db).await?))
}

// ---- Create -----------------------------------------------------------------

#[derive(Deserialize, Default)]
pub struct EmployeeBody {
    name: Option<String>,
    phone: Option<String>,
    email: Option<String>,
    employee_no: Option<String>,
    position: Option<String>,
    location_id: Option<i64>,
    employment_type: Option<String>,
    join_date: Option<String>,
    birth_date: Option<String>,
    address: Option<String>,
    emergency_name: Option<String>,
    emergency_phone: Option<String>,
    bank_name: Option<String>,
    bank_account: Option<String>,
    bank_holder: Option<String>,
    #[serde(default, deserialize_with = "crate::extract::nullable")]
    leave_quota: Option<Option<i64>>,
    #[serde(default, deserialize_with = "crate::extract::nullable")]
    probation_end: Option<Option<String>>,
    /// Make an employee record for an existing user (e.g. the owner).
    user_id: Option<i64>,
}

struct Checked {
    phone: Option<String>,
    email: Option<String>,
}

fn check_contact(b: &EmployeeBody) -> ApiResult<Checked> {
    let phone = match optional_text(b.phone.as_deref(), "phone", 30)? {
        None => None,
        Some(p) => Some(normalize_phone(&p).ok_or(ApiError::invalid("phone"))?),
    };
    let email = match optional_text(b.email.as_deref(), "email", 120)? {
        None => None,
        Some(e) => Some(normalize_email(&e).ok_or(ApiError::invalid("email"))?),
    };
    Ok(Checked { phone, email })
}

/// `Some(None)` clears it; a set date must not be before the join date.
fn check_probation(
    v: Option<&Option<String>>,
    join_date: &str,
) -> ApiResult<Option<Option<String>>> {
    let Some(v) = v else { return Ok(None) };
    let d = check_date(v.as_deref(), "probation_end")?;
    if d.as_deref().is_some_and(|d| d < join_date) {
        return Err(ApiError::validation(
            "probation_end",
            "employee.probation_before_join",
        ));
    }
    Ok(Some(d))
}

fn check_date(v: Option<&str>, field: &'static str) -> ApiResult<Option<String>> {
    match v.map(str::trim) {
        None | Some("") => Ok(None),
        Some(s) => parse_date(s)
            .map(|d| Some(fmt_date(d)))
            .ok_or(ApiError::invalid(field)),
    }
}

async fn check_location(db: &sqlx::SqlitePool, id: i64) -> ApiResult<()> {
    let found: Option<i64> =
        sqlx::query_scalar("SELECT id FROM locations WHERE id = ? AND active = 1")
            .bind(id)
            .fetch_optional(db)
            .await?;
    found.map(|_| ()).ok_or(ApiError::invalid("location_id"))
}

#[derive(Serialize)]
struct Created {
    id: i64,
    user_id: i64,
    invite: Option<LinkCreated>,
}

async fn create(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    JsonBody(b): JsonBody<EmployeeBody>,
) -> ApiResult<Json<Created>> {
    let position = required_text(b.position.as_deref().unwrap_or_default(), "position", 80)?;
    let location_id = b.location_id.ok_or(ApiError::required("location_id"))?;
    check_location(&state.db, location_id).await?;
    let employment_type = b
        .employment_type
        .clone()
        .unwrap_or_else(|| "permanent".into());
    if !EMPLOYMENT_TYPES.contains(&employment_type.as_str()) {
        return Err(ApiError::invalid("employment_type"));
    }
    let now = state.clock.now();
    let biz = business(&state.db).await?;
    let join_date = check_date(b.join_date.as_deref(), "join_date")?
        .unwrap_or_else(|| fmt_date(local_date(now, &biz.timezone)));
    let birth_date = check_date(b.birth_date.as_deref(), "birth_date")?;
    let employee_no = optional_text(b.employee_no.as_deref(), "employee_no", 30)?;
    let leave_quota = b.leave_quota.flatten();
    if leave_quota.is_some_and(|q| !(0..=365).contains(&q)) {
        return Err(ApiError::invalid("leave_quota"));
    }
    let probation_end = check_probation(b.probation_end.as_ref(), &join_date)?.flatten();

    let mut tx = state.db.begin().await?;
    let (user_id, invite) = if let Some(uid) = b.user_id {
        let exists: Option<i64> =
            sqlx::query_scalar("SELECT id FROM users WHERE id = ? AND active = 1")
                .bind(uid)
                .fetch_optional(&mut *tx)
                .await?;
        exists.ok_or(ApiError::invalid("user_id"))?;
        (uid, None)
    } else {
        let name = required_text(b.name.as_deref().unwrap_or_default(), "name", 100)?;
        let c = check_contact(&b)?;
        if c.phone.is_none() && c.email.is_none() {
            return Err(ApiError::required("phone"));
        }
        let uid: i64 = sqlx::query_scalar(
            "INSERT INTO users (name, phone, email, created_at) VALUES (?, ?, ?, ?) RETURNING id",
        )
        .bind(&name)
        .bind(&c.phone)
        .bind(&c.email)
        .bind(fmt_ts(now))
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| duplicate_contact(e, &c))?;
        let link = make_link(&mut tx, now, uid, "invite", admin.id).await?;
        (uid, Some(link))
    };
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO employees (user_id, employee_no, position, location_id, employment_type, join_date,
            birth_date, address, emergency_name, emergency_phone, bank_name, bank_account, bank_holder,
            leave_quota, probation_end, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?) RETURNING id",
    )
    .bind(user_id)
    .bind(employee_no)
    .bind(&position)
    .bind(location_id)
    .bind(&employment_type)
    .bind(&join_date)
    .bind(birth_date)
    .bind(optional_text(b.address.as_deref(), "address", 300)?)
    .bind(optional_text(b.emergency_name.as_deref(), "emergency_name", 100)?)
    .bind(optional_text(b.emergency_phone.as_deref(), "emergency_phone", 30)?)
    .bind(optional_text(b.bank_name.as_deref(), "bank_name", 60)?)
    .bind(optional_text(b.bank_account.as_deref(), "bank_account", 40)?)
    .bind(optional_text(b.bank_holder.as_deref(), "bank_holder", 100)?)
    .bind(leave_quota)
    .bind(&probation_end)
    .bind(fmt_ts(now))
    .bind(fmt_ts(now))
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| match &e {
        sqlx::Error::Database(d) if d.is_unique_violation() => ApiError::conflict("employee.already_exists"),
        _ => e.into(),
    })?;
    // Setup step 6 is about inviting people; the owner's own record doesn't count.
    if invite.is_some() {
        complete_step(&mut tx, "employees").await?;
    }
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "employee.created",
        Some(("employee", id)),
        json!({ "position": position }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(Created {
        id,
        user_id,
        invite,
    }))
}

/// Employee data an employee may ask to change, with the admin form's length limits.
pub const PROFILE_FIELDS: [(&str, usize); 7] = [
    ("phone", 30),
    ("address", 300),
    ("emergency_name", 100),
    ("emergency_phone", 30),
    ("bank_name", 60),
    ("bank_account", 40),
    ("bank_holder", 100),
];

/// Clean one requested value with the same rules as the admin form (empty clears).
pub fn clean_profile_value(
    field: &'static str,
    max: usize,
    raw: &str,
) -> ApiResult<Option<String>> {
    let v = optional_text(Some(raw), field, max)?;
    match (field, v) {
        ("phone", Some(p)) => normalize_phone(&p)
            .map(Some)
            .ok_or(ApiError::invalid("phone")),
        (_, v) => Ok(v),
    }
}

/// Current values of the fields in `PROFILE_FIELDS`, in the same order.
pub async fn current_profile(
    db: &sqlx::SqlitePool,
    employee_id: i64,
) -> ApiResult<Vec<Option<String>>> {
    use sqlx::Row;
    let row = sqlx::query(
        "SELECT u.phone, e.address, e.emergency_name, e.emergency_phone, e.bank_name, e.bank_account, e.bank_holder
         FROM employees e JOIN users u ON u.id = e.user_id WHERE e.id = ?",
    )
    .bind(employee_id)
    .fetch_optional(db)
    .await?
    .ok_or_else(ApiError::not_found)?;
    (0..PROFILE_FIELDS.len())
        .map(|i| row.try_get::<Option<String>, _>(i).map_err(Into::into))
        .collect()
}

/// Write approved profile changes (`{field: {"from", "to"}}`). A phone that is taken now fails.
pub async fn apply_profile(
    tx: &mut sqlx::SqliteConnection,
    employee_id: i64,
    changes: &serde_json::Map<String, Value>,
) -> ApiResult<()> {
    for (field, _) in PROFILE_FIELDS {
        let Some(change) = changes.get(field) else {
            continue;
        };
        let to = change["to"].as_str();
        if field == "phone" {
            let c = Checked {
                phone: to.map(str::to_string),
                email: None,
            };
            sqlx::query("UPDATE users SET phone = ? WHERE id = (SELECT user_id FROM employees WHERE id = ?)")
                .bind(to)
                .bind(employee_id)
                .execute(&mut *tx)
                .await
                .map_err(|e| duplicate_contact(e, &c))?;
        } else {
            // Field names come from the fixed list above, never from the request.
            let sql = format!("UPDATE employees SET {field} = ? WHERE id = ?");
            sqlx::query(sqlx::AssertSqlSafe(sql))
                .bind(to)
                .bind(employee_id)
                .execute(&mut *tx)
                .await?;
        }
    }
    Ok(())
}

fn duplicate_contact(e: sqlx::Error, c: &Checked) -> ApiError {
    if let sqlx::Error::Database(d) = &e
        && d.is_unique_violation()
    {
        let msg = d.message();
        if msg.contains("users.email") && c.email.is_some() {
            return ApiError::validation("email", "employee.email_taken");
        }
        return ApiError::validation("phone", "employee.phone_taken");
    }
    e.into()
}

// ---- Detail -----------------------------------------------------------------

#[derive(Serialize, sqlx::FromRow)]
struct EmployeeDetail {
    id: i64,
    user_id: i64,
    name: String,
    phone: Option<String>,
    email: Option<String>,
    employee_no: Option<String>,
    position: String,
    location_id: i64,
    location_name: String,
    employment_type: String,
    join_date: String,
    birth_date: Option<String>,
    address: Option<String>,
    emergency_name: Option<String>,
    emergency_phone: Option<String>,
    bank_name: Option<String>,
    bank_account: Option<String>,
    bank_holder: Option<String>,
    leave_quota: Option<i64>,
    probation_end: Option<String>,
    exit_date: Option<String>,
    exit_reason: Option<String>,
    exit_note: Option<String>,
    active: bool,
    deactivated_at: Option<String>,
    deactivation_reason: Option<String>,
    has_photo: bool,
    has_password: bool,
    is_admin: bool,
    is_owner: bool,
}

/// Admins see everyone; an employee sees only themself.
pub fn can_view(user: &CurrentUser, employee_id: i64) -> ApiResult<()> {
    if user.is_admin || user.employee_id == Some(employee_id) {
        Ok(())
    } else {
        Err(ApiError::forbidden())
    }
}

async fn detail(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<Value>> {
    can_view(&user, id)?;
    let e = sqlx::query_as::<_, EmployeeDetail>(
        "SELECT e.id, e.user_id, u.name, u.phone, u.email, e.employee_no, e.position, e.location_id,
                l.name AS location_name, e.employment_type, e.join_date, e.birth_date, e.address,
                e.emergency_name, e.emergency_phone, e.bank_name, e.bank_account, e.bank_holder,
                e.leave_quota, e.probation_end, e.exit_date, e.exit_reason, e.exit_note, e.active, e.deactivated_at, e.deactivation_reason,
                e.photo_path IS NOT NULL AS has_photo, u.password_hash IS NOT NULL AS has_password,
                u.is_admin, u.is_owner
         FROM employees e JOIN users u ON u.id = e.user_id JOIN locations l ON l.id = e.location_id
         WHERE e.id = ?",
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(ApiError::not_found)?;
    let biz = business(&state.db).await?;
    let mut v = serde_json::to_value(&e).map_err(|_| ApiError::internal())?;
    v["leave_quota_effective"] = json!(e.leave_quota.unwrap_or(biz.default_leave_days));
    let invite_pending: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM account_links WHERE user_id = ? AND kind = 'invite' AND used_at IS NULL AND expires_at > ?)",
    )
    .bind(e.user_id)
    .bind(fmt_ts(state.clock.now()))
    .fetch_one(&state.db)
    .await?;
    v["invite_pending"] = json!(invite_pending);
    Ok(Json(v))
}

// ---- Update -----------------------------------------------------------------

async fn update(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<i64>,
    JsonBody(b): JsonBody<EmployeeBody>,
) -> ApiResult<Json<Value>> {
    let user_id: i64 = sqlx::query_scalar("SELECT user_id FROM employees WHERE id = ?")
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(ApiError::not_found)?;
    if let Some(l) = b.location_id {
        check_location(&state.db, l).await?;
    }
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    let mut changed = Vec::<&str>::new();

    if let Some(name) = &b.name {
        let name = required_text(name, "name", 100)?;
        sqlx::query("UPDATE users SET name = ? WHERE id = ?")
            .bind(name)
            .bind(user_id)
            .execute(&mut *tx)
            .await?;
        changed.push("name");
    }
    if b.phone.is_some() || b.email.is_some() {
        let c = check_contact(&b)?;
        if b.phone.is_some() {
            sqlx::query("UPDATE users SET phone = ? WHERE id = ?")
                .bind(&c.phone)
                .bind(user_id)
                .execute(&mut *tx)
                .await
                .map_err(|e| {
                    duplicate_contact(
                        e,
                        &Checked {
                            phone: c.phone.clone(),
                            email: None,
                        },
                    )
                })?;
            changed.push("phone");
        }
        if b.email.is_some() {
            sqlx::query("UPDATE users SET email = ? WHERE id = ?")
                .bind(&c.email)
                .bind(user_id)
                .execute(&mut *tx)
                .await
                .map_err(|e| {
                    duplicate_contact(
                        e,
                        &Checked {
                            phone: None,
                            email: c.email.clone(),
                        },
                    )
                })?;
            changed.push("email");
        }
        let (p, m): (Option<String>, Option<String>) =
            sqlx::query_as("SELECT phone, email FROM users WHERE id = ?")
                .bind(user_id)
                .fetch_one(&mut *tx)
                .await?;
        if p.is_none() && m.is_none() {
            return Err(ApiError::required("phone"));
        }
    }

    macro_rules! set_text {
        ($field:ident, $max:expr) => {
            if let Some(v) = &b.$field {
                let v = optional_text(Some(v), stringify!($field), $max)?;
                sqlx::query(concat!(
                    "UPDATE employees SET ",
                    stringify!($field),
                    " = ? WHERE id = ?"
                ))
                .bind(v)
                .bind(id)
                .execute(&mut *tx)
                .await?;
                changed.push(stringify!($field));
            }
        };
    }
    if let Some(v) = &b.position {
        let v = required_text(v, "position", 80)?;
        sqlx::query("UPDATE employees SET position = ? WHERE id = ?")
            .bind(v)
            .bind(id)
            .execute(&mut *tx)
            .await?;
        changed.push("position");
    }
    set_text!(employee_no, 30);
    set_text!(address, 300);
    set_text!(emergency_name, 100);
    set_text!(emergency_phone, 30);
    set_text!(bank_name, 60);
    set_text!(bank_account, 40);
    set_text!(bank_holder, 100);
    if let Some(l) = b.location_id {
        sqlx::query("UPDATE employees SET location_id = ? WHERE id = ?")
            .bind(l)
            .bind(id)
            .execute(&mut *tx)
            .await?;
        changed.push("location_id");
    }
    if let Some(t) = &b.employment_type {
        if !EMPLOYMENT_TYPES.contains(&t.as_str()) {
            return Err(ApiError::invalid("employment_type"));
        }
        sqlx::query("UPDATE employees SET employment_type = ? WHERE id = ?")
            .bind(t)
            .bind(id)
            .execute(&mut *tx)
            .await?;
        changed.push("employment_type");
    }
    if b.join_date.is_some() {
        let d = check_date(b.join_date.as_deref(), "join_date")?
            .ok_or(ApiError::required("join_date"))?;
        sqlx::query("UPDATE employees SET join_date = ? WHERE id = ?")
            .bind(d)
            .bind(id)
            .execute(&mut *tx)
            .await?;
        changed.push("join_date");
    }
    if b.birth_date.is_some() {
        let d = check_date(b.birth_date.as_deref(), "birth_date")?;
        sqlx::query("UPDATE employees SET birth_date = ? WHERE id = ?")
            .bind(d)
            .bind(id)
            .execute(&mut *tx)
            .await?;
        changed.push("birth_date");
    }
    if b.probation_end.is_some() {
        let join: String = sqlx::query_scalar("SELECT join_date FROM employees WHERE id = ?")
            .bind(id)
            .fetch_one(&mut *tx)
            .await?;
        let d = check_probation(b.probation_end.as_ref(), &join)?.flatten();
        sqlx::query("UPDATE employees SET probation_end = ? WHERE id = ?")
            .bind(d)
            .bind(id)
            .execute(&mut *tx)
            .await?;
        changed.push("probation_end");
    }
    if let Some(q) = b.leave_quota {
        if q.is_some_and(|q| !(0..=365).contains(&q)) {
            return Err(ApiError::invalid("leave_quota"));
        }
        sqlx::query("UPDATE employees SET leave_quota = ? WHERE id = ?")
            .bind(q)
            .bind(id)
            .execute(&mut *tx)
            .await?;
        changed.push("leave_quota");
    }
    if !changed.is_empty() {
        sqlx::query("UPDATE employees SET updated_at = ? WHERE id = ?")
            .bind(fmt_ts(now))
            .bind(id)
            .execute(&mut *tx)
            .await?;
        activity::log(
            &mut tx,
            now,
            Some(admin.id),
            "employee.updated",
            Some(("employee", id)),
            json!({ "fields": changed }),
        )
        .await?;
    }
    tx.commit().await?;
    Ok(ok())
}

// ---- Deactivate / reactivate -----------------------------------------------

#[derive(Deserialize, Default)]
struct DeactivateBody {
    reason: Option<String>,
    date: Option<String>,
}

/// Close an employee record and, unless it is the owner, the account (sessions,
/// unused links and admin rights go too). Shared by deactivate and offboarding.
pub async fn deactivate_now(
    tx: &mut sqlx::SqliteConnection,
    id: i64,
    user_id: i64,
    is_owner: bool,
    date: &str,
    reason: Option<&str>,
    now: time::OffsetDateTime,
) -> ApiResult<()> {
    sqlx::query("UPDATE employees SET active = 0, deactivated_at = ?, deactivation_reason = ?, updated_at = ? WHERE id = ?")
        .bind(date)
        .bind(reason)
        .bind(fmt_ts(now))
        .bind(id)
        .execute(&mut *tx)
        .await?;
    // Whoever leaves can no longer sign in, admins included (they also lose admin
    // rights). Only the owner keeps the account, so the business is never locked out.
    if !is_owner {
        sqlx::query("UPDATE users SET active = 0, is_admin = 0 WHERE id = ?")
            .bind(user_id)
            .execute(&mut *tx)
            .await?;
        sqlx::query("DELETE FROM sessions WHERE user_id = ?")
            .bind(user_id)
            .execute(&mut *tx)
            .await?;
        sqlx::query("DELETE FROM account_links WHERE user_id = ? AND used_at IS NULL")
            .bind(user_id)
            .execute(&mut *tx)
            .await?;
    }
    Ok(())
}

pub const EXIT_REASONS: [&str; 4] = ["resigned", "contract_end", "dismissed", "other"];

#[derive(Deserialize, Default)]
#[serde(default)]
struct OffboardBody {
    last_day: Option<String>,
    reason: Option<String>,
    note: Option<String>,
    /// Assets handed back on the last day.
    returned: Vec<i64>,
}

/// Plan an employee's exit (11.5). A last day before today closes the account now;
/// otherwise it stays open and `tasks::finish_exits` closes it the day after.
async fn offboard(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<i64>,
    JsonBody(b): JsonBody<OffboardBody>,
) -> ApiResult<Json<Value>> {
    let (user_id, is_owner): (i64, bool) = sqlx::query_as(
        "SELECT e.user_id, u.is_owner FROM employees e JOIN users u ON u.id = e.user_id WHERE e.id = ? AND e.active = 1",
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(ApiError::not_found)?;
    let last_day =
        check_date(b.last_day.as_deref(), "last_day")?.ok_or(ApiError::required("last_day"))?;
    let reason = b.reason.as_deref().unwrap_or_default();
    if !EXIT_REASONS.contains(&reason) {
        return Err(ApiError::invalid("reason"));
    }
    let note = optional_text(b.note.as_deref(), "note", 300)?;
    let now = state.clock.now();
    let today = fmt_date(local_date(now, &business(&state.db).await?.timezone));
    let scheduled = last_day >= today;
    let mut tx = state.db.begin().await?;
    sqlx::query("UPDATE employees SET exit_date = ?, exit_reason = ?, exit_note = ?, updated_at = ? WHERE id = ?")
        .bind(&last_day)
        .bind(reason)
        .bind(&note)
        .bind(fmt_ts(now))
        .bind(id)
        .execute(&mut *tx)
        .await?;
    for asset in &b.returned {
        sqlx::query("UPDATE assets SET returned_on = ? WHERE id = ? AND employee_id = ? AND returned_on IS NULL")
            .bind(&last_day)
            .bind(asset)
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    if !scheduled {
        deactivate_now(&mut tx, id, user_id, is_owner, &last_day, Some(reason), now).await?;
    }
    activity::log(&mut tx, now, Some(admin.id), "employee.offboarded", Some(("employee", id)),
        json!({ "last_day": last_day, "reason": reason, "note": note, "returned": b.returned, "scheduled": scheduled })).await?;
    tx.commit().await?;
    Ok(Json(json!({ "scheduled": scheduled })))
}

async fn cancel_offboard(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    let r = sqlx::query("UPDATE employees SET exit_date = NULL, exit_reason = NULL, exit_note = NULL, updated_at = ? WHERE id = ? AND active = 1 AND exit_date IS NOT NULL")
        .bind(fmt_ts(now))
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
        "employee.offboard_cancelled",
        Some(("employee", id)),
        json!({}),
    )
    .await?;
    tx.commit().await?;
    Ok(ok())
}

async fn deactivate(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<i64>,
    JsonBody(b): JsonBody<DeactivateBody>,
) -> ApiResult<Json<Value>> {
    let (user_id, is_owner): (i64, bool) = sqlx::query_as(
        "SELECT e.user_id, u.is_owner FROM employees e JOIN users u ON u.id = e.user_id WHERE e.id = ? AND e.active = 1",
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(ApiError::not_found)?;
    let reason = optional_text(b.reason.as_deref(), "reason", 300)?;
    let now = state.clock.now();
    let biz = business(&state.db).await?;
    let date = check_date(b.date.as_deref(), "date")?
        .unwrap_or_else(|| fmt_date(local_date(now, &biz.timezone)));
    let mut tx = state.db.begin().await?;
    deactivate_now(
        &mut tx,
        id,
        user_id,
        is_owner,
        &date,
        reason.as_deref(),
        now,
    )
    .await?;
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "employee.deactivated",
        Some(("employee", id)),
        json!({ "reason": reason, "date": date }),
    )
    .await?;
    tx.commit().await?;
    Ok(ok())
}

async fn reactivate(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let user_id: i64 =
        sqlx::query_scalar("SELECT user_id FROM employees WHERE id = ? AND active = 0")
            .bind(id)
            .fetch_optional(&state.db)
            .await?
            .ok_or_else(ApiError::not_found)?;
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    sqlx::query("UPDATE employees SET active = 1, deactivated_at = NULL, deactivation_reason = NULL, exit_date = NULL, exit_reason = NULL, exit_note = NULL, updated_at = ? WHERE id = ?")
        .bind(fmt_ts(now))
        .bind(id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("UPDATE users SET active = 1 WHERE id = ?")
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "employee.reactivated",
        Some(("employee", id)),
        json!({}),
    )
    .await?;
    tx.commit().await?;
    Ok(ok())
}

// ---- Photo ------------------------------------------------------------------

async fn photo(
    State(state): State<AppState>,
    _user: CurrentUser,
    Path(id): Path<i64>,
) -> ApiResult<Response> {
    // Profile photos are visible to every signed-in user (shown in lists and announcements).
    let path: Option<String> = sqlx::query_scalar("SELECT photo_path FROM employees WHERE id = ?")
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .flatten();
    let path = path.ok_or_else(ApiError::not_found)?;
    files::serve(&state.files_dir(), &path, None).await
}

async fn upload_photo(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<i64>,
    mp: Multipart,
) -> ApiResult<Json<Value>> {
    can_view(&user, id)?;
    let form = files::read_form(mp, files::MAX_PHOTO * 4).await?;
    let file = form.file.ok_or(ApiError::required("file"))?;
    if !file.kind.is_image() {
        return Err(ApiError::validation("file", "upload.bad_type"));
    }
    let jpeg = tokio::task::spawn_blocking(move || files::reencode_jpeg(&file.bytes, 512, 85))
        .await
        .map_err(|_| ApiError::internal())??;
    let rel = files::store(&state.files_dir(), "avatars", "jpg", &jpeg).await?;
    let old: Option<String> = sqlx::query_scalar("SELECT photo_path FROM employees WHERE id = ?")
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(ApiError::not_found)?;
    sqlx::query("UPDATE employees SET photo_path = ? WHERE id = ?")
        .bind(&rel)
        .bind(id)
        .execute(&state.db)
        .await?;
    files::remove(&state.files_dir(), old.as_deref()).await;
    Ok(ok())
}

// ---- Documents --------------------------------------------------------------

#[derive(Serialize, sqlx::FromRow)]
struct DocumentRow {
    id: i64,
    employee_id: i64,
    doc_type: String,
    title: String,
    note: String,
    file_name: String,
    mime: String,
    size: i64,
    contract_start: Option<String>,
    contract_end: Option<String>,
    created_at: String,
}

async fn list_documents(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<Vec<DocumentRow>>> {
    can_view(&user, id)?;
    Ok(Json(
        sqlx::query_as::<_, DocumentRow>(
            "SELECT id, employee_id, doc_type, title, note, file_name, mime, size, contract_start, contract_end, created_at
             FROM documents WHERE employee_id = ? ORDER BY created_at DESC",
        )
        .bind(id)
        .fetch_all(&state.db)
        .await?,
    ))
}

async fn upload_document(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<i64>,
    mp: Multipart,
) -> ApiResult<Json<Value>> {
    let exists: Option<i64> = sqlx::query_scalar("SELECT id FROM employees WHERE id = ?")
        .bind(id)
        .fetch_optional(&state.db)
        .await?;
    exists.ok_or_else(ApiError::not_found)?;
    let form = files::read_form(mp, files::MAX_DOCUMENT).await?;
    let doc_type = form.text("doc_type").unwrap_or("other").to_string();
    if !DOC_TYPES.contains(&doc_type.as_str()) {
        return Err(ApiError::invalid("doc_type"));
    }
    let title = optional_text(form.text("title"), "title", 100)?.unwrap_or_default();
    let note = optional_text(form.text("note"), "note", 500)?.unwrap_or_default();
    let (start, end) = if doc_type == "contract" {
        let s = check_date(form.text("contract_start"), "contract_start")?;
        let e = check_date(form.text("contract_end"), "contract_end")?;
        if let (Some(s), Some(e)) = (&s, &e)
            && e < s
        {
            return Err(ApiError::validation(
                "contract_end",
                "contract.end_before_start",
            ));
        }
        (s, e)
    } else {
        (None, None)
    };
    let file = form.file.ok_or(ApiError::required("file"))?;
    let (bytes, kind, name) = if file.kind.is_image() {
        // Images are re-encoded to strip metadata (ID card photos often carry GPS).
        let name = file.name.clone();
        let jpeg = tokio::task::spawn_blocking(move || files::reencode_jpeg(&file.bytes, 2400, 85))
            .await
            .map_err(|_| ApiError::internal())??;
        let name = match name.rsplit_once('.') {
            Some((stem, _)) => format!("{stem}.jpg"),
            None => format!("{name}.jpg"),
        };
        (jpeg, files::Kind::Jpeg, name)
    } else {
        (file.bytes, file.kind, file.name)
    };
    let rel = files::store(&state.files_dir(), "documents", kind.ext(), &bytes).await?;
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    let doc_id: i64 = sqlx::query_scalar(
        "INSERT INTO documents (employee_id, doc_type, title, note, file_path, file_name, mime, size,
            contract_start, contract_end, uploaded_by, created_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?) RETURNING id",
    )
    .bind(id)
    .bind(&doc_type)
    .bind(title)
    .bind(note)
    .bind(&rel)
    .bind(&name)
    .bind(kind.mime())
    .bind(bytes.len() as i64)
    .bind(start)
    .bind(end)
    .bind(admin.id)
    .bind(fmt_ts(now))
    .fetch_one(&mut *tx)
    .await?;
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "document.uploaded",
        Some(("employee", id)),
        json!({ "doc_type": doc_type, "document_id": doc_id }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "id": doc_id })))
}

async fn delete_document(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let (employee_id, path, doc_type): (i64, String, String) =
        sqlx::query_as("SELECT employee_id, file_path, doc_type FROM documents WHERE id = ?")
            .bind(id)
            .fetch_optional(&state.db)
            .await?
            .ok_or_else(ApiError::not_found)?;
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    sqlx::query("DELETE FROM documents WHERE id = ?")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "document.deleted",
        Some(("employee", employee_id)),
        json!({ "doc_type": doc_type, "document_id": id }),
    )
    .await?;
    tx.commit().await?;
    files::remove(&state.files_dir(), Some(&path)).await;
    Ok(ok())
}

async fn document_file(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<i64>,
) -> ApiResult<Response> {
    let (employee_id, path, name): (i64, String, String) =
        sqlx::query_as("SELECT employee_id, file_path, file_name FROM documents WHERE id = ?")
            .bind(id)
            .fetch_optional(&state.db)
            .await?
            .ok_or_else(ApiError::not_found)?;
    can_view(&user, employee_id)?;
    files::serve(&state.files_dir(), &path, Some(&name)).await
}

#[derive(Deserialize)]
struct ExpiringQuery {
    days: Option<i64>,
}

#[derive(Serialize, sqlx::FromRow)]
struct ExpiringRow {
    employee_id: i64,
    name: String,
    position: String,
    contract_end: String,
}

/// Active employees whose latest contract ends within `days` (default 30), or already ended.
async fn expiring_contracts(
    State(state): State<AppState>,
    AdminUser(_): AdminUser,
    Query(q): Query<ExpiringQuery>,
) -> ApiResult<Json<Vec<ExpiringRow>>> {
    let biz = business(&state.db).await?;
    let today = local_date(state.clock.now(), &biz.timezone);
    let until = today + Duration::days(q.days.unwrap_or(30).clamp(1, 365));
    Ok(Json(
        sqlx::query_as::<_, ExpiringRow>(
            "SELECT e.id AS employee_id, u.name, e.position, x.contract_end FROM employees e
             JOIN users u ON u.id = e.user_id
             JOIN (SELECT employee_id, max(contract_end) AS contract_end FROM documents
                   WHERE doc_type = 'contract' AND contract_end IS NOT NULL GROUP BY employee_id) x
               ON x.employee_id = e.id
             WHERE e.active = 1 AND x.contract_end <= ? ORDER BY x.contract_end",
        )
        .bind(fmt_date(until))
        .fetch_all(&state.db)
        .await?,
    ))
}

#[derive(Serialize, sqlx::FromRow)]
struct ProbationRow {
    employee_id: i64,
    name: String,
    position: String,
    probation_end: String,
}

/// Active employees whose probation ends between today and `days` ahead (default 14).
async fn probation_ending(
    State(state): State<AppState>,
    AdminUser(_): AdminUser,
    Query(q): Query<ExpiringQuery>,
) -> ApiResult<Json<Vec<ProbationRow>>> {
    let biz = business(&state.db).await?;
    let today = local_date(state.clock.now(), &biz.timezone);
    let until = today + Duration::days(q.days.unwrap_or(14).clamp(1, 365));
    Ok(Json(
        sqlx::query_as::<_, ProbationRow>(
            "SELECT e.id AS employee_id, u.name, e.position, e.probation_end FROM employees e
             JOIN users u ON u.id = e.user_id
             WHERE e.active = 1 AND e.probation_end BETWEEN ? AND ? ORDER BY e.probation_end",
        )
        .bind(fmt_date(today))
        .bind(fmt_date(until))
        .fetch_all(&state.db)
        .await?,
    ))
}

// ---- Warning letters (SP) ---------------------------------------------------

#[derive(Serialize, sqlx::FromRow)]
struct WarningRow {
    id: i64,
    employee_id: i64,
    level: i64,
    issued_on: String,
    valid_until: String,
    reason: String,
    file_name: Option<String>,
    created_at: String,
}

async fn list_warnings(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<Value>> {
    can_view(&user, id)?;
    let rows = sqlx::query_as::<_, WarningRow>(
        "SELECT id, employee_id, level, issued_on, valid_until, reason, file_name, created_at
         FROM warnings WHERE employee_id = ? ORDER BY issued_on DESC, id DESC",
    )
    .bind(id)
    .fetch_all(&state.db)
    .await?;
    let biz = business(&state.db).await?;
    let today = fmt_date(local_date(state.clock.now(), &biz.timezone));
    let items: Vec<Value> = rows
        .into_iter()
        .map(|w| {
            let active = w.valid_until >= today;
            let mut v = serde_json::to_value(&w).unwrap_or_default();
            v["active"] = json!(active);
            v
        })
        .collect();
    Ok(Json(json!(items)))
}

async fn create_warning(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<i64>,
    mp: Multipart,
) -> ApiResult<Json<Value>> {
    let user_id: i64 = sqlx::query_scalar("SELECT user_id FROM employees WHERE id = ?")
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(ApiError::not_found)?;
    let form = files::read_form(mp, files::MAX_DOCUMENT).await?;
    let level: i64 = form
        .text("level")
        .and_then(|v| v.trim().parse().ok())
        .filter(|l| (1..=3).contains(l))
        .ok_or(ApiError::invalid("level"))?;
    let biz = business(&state.db).await?;
    let now = state.clock.now();
    let issued = check_date(form.text("issued_on"), "issued_on")?
        .and_then(|s| parse_date(&s))
        .unwrap_or_else(|| local_date(now, &biz.timezone));
    // Default validity is 6 months (common practice under the Manpower Act).
    let valid_until = match check_date(form.text("valid_until"), "valid_until")? {
        Some(v) => v,
        None => fmt_date(add_months(issued, 6)),
    };
    if valid_until < fmt_date(issued) {
        return Err(ApiError::validation(
            "valid_until",
            "warning.until_before_issued",
        ));
    }
    let reason = required_text(form.text("reason").unwrap_or_default(), "reason", 1000)?;
    let (path, name) = match form.file {
        Some(f) => (
            Some(files::store(&state.files_dir(), "warnings", f.kind.ext(), &f.bytes).await?),
            Some(f.name),
        ),
        None => (None, None),
    };
    let mut tx = state.db.begin().await?;
    let wid: i64 = sqlx::query_scalar(
        "INSERT INTO warnings (employee_id, level, issued_on, valid_until, reason, file_path, file_name, issued_by, created_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?) RETURNING id",
    )
    .bind(id)
    .bind(level)
    .bind(fmt_date(issued))
    .bind(&valid_until)
    .bind(&reason)
    .bind(path)
    .bind(name)
    .bind(admin.id)
    .bind(fmt_ts(now))
    .fetch_one(&mut *tx)
    .await?;
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "warning.issued",
        Some(("employee", id)),
        json!({ "level": level, "warning_id": wid }),
    )
    .await?;
    activity::notify(
        &mut tx,
        now,
        user_id,
        "warning_issued",
        json!({ "level": level }),
        Some("/me/profile"),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "id": wid })))
}

async fn warning_file(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<i64>,
) -> ApiResult<Response> {
    let (employee_id, path, name): (i64, Option<String>, Option<String>) =
        sqlx::query_as("SELECT employee_id, file_path, file_name FROM warnings WHERE id = ?")
            .bind(id)
            .fetch_optional(&state.db)
            .await?
            .ok_or_else(ApiError::not_found)?;
    can_view(&user, employee_id)?;
    let path = path.ok_or_else(ApiError::not_found)?;
    files::serve(&state.files_dir(), &path, name.as_deref()).await
}

/// Add calendar months, clamping the day to the end of the target month.
pub fn add_months(d: time::Date, months: u32) -> time::Date {
    let total = d.month() as u32 - 1 + months;
    let year = d.year() + (total / 12) as i32;
    let month = time::Month::try_from((total % 12 + 1) as u8).unwrap_or(time::Month::January);
    let last = month.length(year);
    time::Date::from_calendar_date(year, month, d.day().min(last)).unwrap_or(d)
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::date;

    #[test]
    fn add_months_clamps_day() {
        assert_eq!(add_months(date!(2026 - 08 - 31), 6), date!(2027 - 02 - 28));
        assert_eq!(add_months(date!(2026 - 01 - 15), 6), date!(2026 - 07 - 15));
        assert_eq!(add_months(date!(2027 - 08 - 31), 6), date!(2028 - 02 - 29));
    }
}
