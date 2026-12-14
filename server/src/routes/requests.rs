//! Requests: leave, permit/sick, overtime, reimbursement. One status flow:
//! pending -> approved / rejected / cancelled. Admins can file on behalf of an
//! employee (approved at once, logged).

use axum::extract::{Multipart, Path, Query, State};
use axum::response::Response;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use time::Date;

use crate::AppState;
use crate::activity;
use crate::auth::{AdminUser, CurrentUser, EmployeeUser};
use crate::error::{ApiError, ApiResult};
use crate::extract::{JsonBody, optional_text, required_text};
use crate::files;
use crate::routes::employees::can_view;
use crate::routes::schedule::Planner;
use crate::routes::{business, ok};
use crate::rules::attendance::parse_hm;
use crate::rules::leave::{self, Balance};
use crate::timeutil::{fmt_date, fmt_ts, local_date, parse_date};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/me/requests", get(my_requests).post(create_mine))
        .route("/me/requests/{id}/cancel", post(cancel_mine))
        .route("/me/leave-balance", get(my_balance))
        .route("/requests", get(inbox).post(create_on_behalf))
        .route("/requests/preview", post(preview))
        .route("/requests/{id}", get(detail))
        .route("/requests/{id}/approve", post(approve))
        .route("/requests/{id}/reject", post(reject))
        .route("/requests/{id}/cancel", post(cancel_approved))
        .route("/requests/{id}/paid", post(mark_paid))
        .route("/requests/{id}/attachment", get(attachment))
        .route("/employees/{id}/leave-balance", get(employee_balance))
}

pub const KINDS: [&str; 4] = ["leave", "permit", "overtime", "reimbursement"];

// ---- Leave balance ----------------------------------------------------------

/// Working days of `start..=end` for one employee (their shifts and days off).
pub async fn workdays(
    db: &SqlitePool,
    employee_id: i64,
    start: Date,
    end: Date,
    year: Option<i32>,
) -> ApiResult<i64> {
    let planner = Planner::load(db, start, end).await?;
    let is_work = |d: Date| planner.day(employee_id, d).schedule.is_some();
    Ok(match year {
        Some(y) => leave::days_in_year(start, end, y, is_work),
        None => leave::working_days(start, end, is_work),
    })
}

pub async fn balance(db: &SqlitePool, employee_id: i64, year: i32) -> ApiResult<Balance> {
    let quota: Option<i64> = sqlx::query_scalar("SELECT leave_quota FROM employees WHERE id = ?")
        .bind(employee_id)
        .fetch_optional(db)
        .await?
        .ok_or_else(ApiError::not_found)?;
    let default: i64 = sqlx::query_scalar("SELECT default_leave_days FROM business WHERE id = 1")
        .fetch_optional(db)
        .await?
        .unwrap_or(12);
    let rows: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT r.start_date, r.end_date, r.status FROM requests r JOIN leave_types t ON t.id = r.leave_type_id
         WHERE r.employee_id = ? AND r.kind = 'leave' AND t.deducts_quota = 1 AND r.status IN ('approved', 'pending')
           AND r.start_date <= ? AND r.end_date >= ?",
    )
    .bind(employee_id)
    .bind(format!("{year}-12-31"))
    .bind(format!("{year}-01-01"))
    .fetch_all(db)
    .await?;
    let (mut used, mut pending) = (0, 0);
    for (s, e, status) in rows {
        let (Some(s), Some(e)) = (parse_date(&s), parse_date(&e)) else {
            continue;
        };
        let n = workdays(db, employee_id, s, e, Some(year)).await?;
        if status == "approved" {
            used += n;
        } else {
            pending += n;
        }
    }
    Ok(leave::balance(quota.unwrap_or(default), used, pending))
}

#[derive(Deserialize)]
struct YearQuery {
    year: Option<i32>,
}

async fn this_year(state: &AppState) -> ApiResult<i32> {
    let biz = business(&state.db).await?;
    Ok(local_date(state.clock.now(), &biz.timezone).year())
}

async fn my_balance(
    State(state): State<AppState>,
    emp: EmployeeUser,
    Query(q): Query<YearQuery>,
) -> ApiResult<Json<Value>> {
    let year = match q.year {
        Some(y) => y,
        None => this_year(&state).await?,
    };
    Ok(Json(
        json!({ "year": year, "balance": balance(&state.db, emp.employee_id, year).await? }),
    ))
}

async fn employee_balance(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<i64>,
    Query(q): Query<YearQuery>,
) -> ApiResult<Json<Value>> {
    can_view(&user, id)?;
    let year = match q.year {
        Some(y) => y,
        None => this_year(&state).await?,
    };
    Ok(Json(
        json!({ "year": year, "balance": balance(&state.db, id, year).await? }),
    ))
}

// ---- Listing ----------------------------------------------------------------

#[derive(Serialize, sqlx::FromRow)]
pub struct RequestRow {
    pub id: i64,
    pub employee_id: i64,
    pub employee_name: String,
    pub position: String,
    pub has_photo: bool,
    pub kind: String,
    pub status: String,
    pub leave_type_id: Option<i64>,
    pub leave_type_code: Option<String>,
    pub leave_type_name: Option<String>,
    pub leave_category: Option<String>,
    pub start_date: String,
    pub end_date: String,
    pub days: i64,
    pub start_min: Option<i64>,
    pub end_min: Option<i64>,
    pub amount: Option<i64>,
    pub category_id: Option<i64>,
    pub category_code: Option<String>,
    pub category_name: Option<String>,
    pub reason: String,
    pub attachment_name: Option<String>,
    pub over_quota: bool,
    pub on_behalf: bool,
    pub decided_by_name: Option<String>,
    pub decided_at: Option<String>,
    pub decision_note: Option<String>,
    pub paid_at: Option<String>,
    pub created_at: String,
    /// Correction details or profile changes (JSON).
    pub payload: Option<sqlx::types::Json<Value>>,
}

const ROW_SELECT: &str = "SELECT r.id, r.employee_id, u.name AS employee_name, e.position, e.photo_path IS NOT NULL AS has_photo,
    r.kind, r.status, r.leave_type_id, t.code AS leave_type_code, t.name AS leave_type_name, t.category AS leave_category,
    r.start_date, r.end_date, r.days, r.start_min, r.end_min, r.amount, r.category_id,
    c.code AS category_code, c.name AS category_name, r.reason, r.attachment_name, r.over_quota, r.on_behalf,
    d.name AS decided_by_name, r.decided_at, r.decision_note, r.paid_at, r.created_at, r.payload
    FROM requests r JOIN employees e ON e.id = r.employee_id JOIN users u ON u.id = e.user_id
    LEFT JOIN leave_types t ON t.id = r.leave_type_id
    LEFT JOIN reimbursement_categories c ON c.id = r.category_id
    LEFT JOIN users d ON d.id = r.decided_by";

#[derive(Deserialize, Default)]
struct ListQuery {
    status: Option<String>,
    kind: Option<String>,
    employee_id: Option<i64>,
    limit: Option<i64>,
}

async fn query_rows(
    db: &SqlitePool,
    q: &ListQuery,
    employee: Option<i64>,
) -> ApiResult<Vec<RequestRow>> {
    let sql = format!(
        "{ROW_SELECT} WHERE (?1 IS NULL OR r.status = ?1) AND (?2 IS NULL OR r.kind = ?2) AND (?3 IS NULL OR r.employee_id = ?3)
         ORDER BY CASE r.status WHEN 'pending' THEN 0 ELSE 1 END, r.created_at DESC, r.id DESC LIMIT ?4"
    );
    let status = q.status.as_deref().filter(|s| *s != "all");
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(status)
        .bind(q.kind.as_deref())
        .bind(employee.or(q.employee_id))
        .bind(q.limit.unwrap_or(200).clamp(1, 1000))
        .fetch_all(db)
        .await?)
}

async fn row_by_id(db: &SqlitePool, id: i64) -> ApiResult<RequestRow> {
    let sql = format!("{ROW_SELECT} WHERE r.id = ?");
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(db)
        .await?
        .ok_or_else(ApiError::not_found)
}

async fn my_requests(
    State(state): State<AppState>,
    emp: EmployeeUser,
    Query(q): Query<ListQuery>,
) -> ApiResult<Json<Vec<RequestRow>>> {
    Ok(Json(
        query_rows(&state.db, &q, Some(emp.employee_id)).await?,
    ))
}

async fn inbox(
    State(state): State<AppState>,
    AdminUser(_): AdminUser,
    Query(q): Query<ListQuery>,
) -> ApiResult<Json<Value>> {
    let rows = query_rows(&state.db, &q, None).await?;
    let counts: Vec<(String, i64)> = sqlx::query_as(
        "SELECT kind, count(*) FROM requests WHERE status = 'pending' GROUP BY kind",
    )
    .fetch_all(&state.db)
    .await?;
    let unpaid: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM requests WHERE kind = 'reimbursement' AND status = 'approved' AND paid_at IS NULL",
    )
    .fetch_one(&state.db)
    .await?;
    let pending: serde_json::Map<String, Value> =
        counts.into_iter().map(|(k, n)| (k, json!(n))).collect();
    Ok(Json(
        json!({ "rows": rows, "pending": pending, "unpaid_reimbursements": unpaid }),
    ))
}

async fn detail(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let row = row_by_id(&state.db, id).await?;
    can_view(&user, row.employee_id)?;
    let start = parse_date(&row.start_date).ok_or_else(ApiError::internal)?;
    let end = parse_date(&row.end_date).ok_or_else(ApiError::internal)?;
    let mut extra = json!({});
    if matches!(row.kind.as_str(), "leave" | "permit") {
        let b = balance(&state.db, row.employee_id, start.year()).await?;
        extra["balance"] = json!(b);
        // Others away on the same days (admins only).
        if user.is_admin {
            let overlap: Vec<(i64, String, String, String, String)> = sqlx::query_as(
                "SELECT r.id, u.name, r.start_date, r.end_date, r.status FROM requests r
                 JOIN employees e ON e.id = r.employee_id JOIN users u ON u.id = e.user_id
                 WHERE r.kind IN ('leave', 'permit') AND r.status IN ('pending', 'approved') AND r.id != ?
                   AND r.employee_id != ? AND r.start_date <= ? AND r.end_date >= ?",
            )
            .bind(id)
            .bind(row.employee_id)
            .bind(&row.end_date)
            .bind(&row.start_date)
            .fetch_all(&state.db)
            .await?;
            extra["overlapping"] = json!(
                overlap
                    .into_iter()
                    .map(|(id, name, s, e, st)| json!({ "id": id, "name": name, "start_date": s, "end_date": e, "status": st }))
                    .collect::<Vec<_>>()
            );
            let planner = Planner::load(&state.db, start, end).await?;
            let mut affected = Vec::new();
            let mut d = start;
            while d <= end {
                let p = planner.day(row.employee_id, d);
                if p.schedule.is_some() {
                    affected.push(json!({ "date": fmt_date(d), "plan": p }));
                }
                d += time::Duration::days(1);
            }
            extra["affected"] = json!(affected);
        }
    }
    let mut v = serde_json::to_value(&row).map_err(|_| ApiError::internal())?;
    if let (Value::Object(m), Value::Object(x)) = (&mut v, extra) {
        m.extend(x);
    }
    Ok(Json(v))
}

// ---- Creating ---------------------------------------------------------------

struct NewRequest {
    kind: String,
    leave_type_id: Option<i64>,
    start: Date,
    end: Date,
    start_min: Option<i64>,
    end_min: Option<i64>,
    amount: Option<i64>,
    category_id: Option<i64>,
    reason: String,
    days: i64,
    over_quota: bool,
    balance: Option<Balance>,
    payload: Option<Value>,
}

fn field<'a>(form: &'a files::Form, k: &str) -> Option<&'a str> {
    form.text(k).map(str::trim).filter(|s| !s.is_empty())
}

/// Validate a request form and work out days and balance.
async fn validate(
    db: &SqlitePool,
    employee_id: i64,
    form: &files::Form,
    exclude: Option<i64>,
) -> ApiResult<NewRequest> {
    let kind = field(form, "kind").unwrap_or_default().to_string();
    if !KINDS.contains(&kind.as_str()) {
        return Err(ApiError::invalid("kind"));
    }
    let start = parse_date(field(form, "start_date").ok_or(ApiError::required("start_date"))?)
        .ok_or(ApiError::invalid("start_date"))?;
    let end = match field(form, "end_date") {
        Some(s) if matches!(kind.as_str(), "leave" | "permit") => {
            parse_date(s).ok_or(ApiError::invalid("end_date"))?
        }
        _ => start,
    };
    if end < start {
        return Err(ApiError::validation("end_date", "request.end_before_start"));
    }
    if (end - start).whole_days() > 366 {
        return Err(ApiError::validation("end_date", "request.too_long"));
    }
    let reason = optional_text(form.text("reason"), "reason", 1000)?.unwrap_or_default();
    let mut r = NewRequest {
        kind: kind.clone(),
        leave_type_id: None,
        start,
        end,
        start_min: None,
        end_min: None,
        amount: None,
        category_id: None,
        reason,
        days: 0,
        over_quota: false,
        balance: None,
        payload: None,
    };
    match kind.as_str() {
        "leave" | "permit" => {
            let tid: i64 = field(form, "leave_type_id")
                .ok_or(ApiError::required("leave_type_id"))?
                .parse()
                .map_err(|_| ApiError::invalid("leave_type_id"))?;
            let t: Option<(String, bool, bool)> =
                sqlx::query_as("SELECT category, deducts_quota, needs_attachment FROM leave_types WHERE id = ? AND active = 1")
                    .bind(tid)
                    .fetch_optional(db)
                    .await?;
            let (category, deducts, needs_attachment) =
                t.ok_or(ApiError::invalid("leave_type_id"))?;
            if (kind == "leave") != (category == "leave") {
                return Err(ApiError::invalid("leave_type_id"));
            }
            if needs_attachment && form.file.is_none() {
                return Err(ApiError::validation("file", "request.attachment_required"));
            }
            r.leave_type_id = Some(tid);
            r.days = workdays(db, employee_id, start, end, None).await?;
            if r.days == 0 {
                return Err(ApiError::validation("start_date", "request.no_workdays"));
            }
            let overlap: i64 = sqlx::query_scalar(
                "SELECT count(*) FROM requests WHERE employee_id = ? AND kind IN ('leave', 'permit')
                 AND status IN ('pending', 'approved') AND start_date <= ? AND end_date >= ? AND (? IS NULL OR id != ?)",
            )
            .bind(employee_id)
            .bind(fmt_date(end))
            .bind(fmt_date(start))
            .bind(exclude)
            .bind(exclude)
            .fetch_one(db)
            .await?;
            if overlap > 0 {
                return Err(ApiError::validation("start_date", "request.overlap"));
            }
            if deducts {
                let b = balance(db, employee_id, start.year()).await?;
                let year_days = workdays(db, employee_id, start, end, Some(start.year())).await?;
                r.over_quota = leave::over_quota(b, year_days);
                r.balance = Some(b);
            }
        }
        "overtime" => {
            let s = parse_hm(field(form, "start_time").ok_or(ApiError::required("start_time"))?)
                .ok_or(ApiError::invalid("start_time"))?;
            let e = parse_hm(field(form, "end_time").ok_or(ApiError::required("end_time"))?)
                .ok_or(ApiError::invalid("end_time"))?;
            if s == e {
                return Err(ApiError::validation("end_time", "request.same_time"));
            }
            r.start_min = Some(s as i64);
            r.end_min = Some(e as i64);
            if r.reason.is_empty() {
                return Err(ApiError::required("reason"));
            }
        }
        "reimbursement" => {
            let amount: i64 = field(form, "amount")
                .ok_or(ApiError::required("amount"))?
                .replace(['.', ',', ' '], "")
                .parse()
                .map_err(|_| ApiError::invalid("amount"))?;
            if !(1..=1_000_000_000).contains(&amount) {
                return Err(ApiError::invalid("amount"));
            }
            let cid: i64 = field(form, "category_id")
                .ok_or(ApiError::required("category_id"))?
                .parse()
                .map_err(|_| ApiError::invalid("category_id"))?;
            let found: Option<i64> = sqlx::query_scalar(
                "SELECT id FROM reimbursement_categories WHERE id = ? AND active = 1",
            )
            .bind(cid)
            .fetch_optional(db)
            .await?;
            found.ok_or(ApiError::invalid("category_id"))?;
            r.amount = Some(amount);
            r.category_id = Some(cid);
        }
        _ => unreachable!(),
    }
    Ok(r)
}

async fn store_attachment(
    state: &AppState,
    form: &mut files::Form,
) -> ApiResult<(Option<String>, Option<String>)> {
    let Some(file) = form.file.take() else {
        return Ok((None, None));
    };
    let (bytes, kind, name) = if file.kind.is_image() {
        let name = file.name.clone();
        let jpeg = tokio::task::spawn_blocking(move || files::reencode_jpeg(&file.bytes, 2000, 82))
            .await
            .map_err(|_| ApiError::internal())??;
        let stem = name
            .rsplit_once('.')
            .map_or(name.as_str(), |(s, _)| s)
            .to_string();
        (jpeg, files::Kind::Jpeg, format!("{stem}.jpg"))
    } else {
        (file.bytes, file.kind, file.name)
    };
    let rel = files::store(&state.files_dir(), "requests", kind.ext(), &bytes).await?;
    Ok((Some(rel), Some(name)))
}

async fn insert(
    state: &AppState,
    employee_id: i64,
    r: &NewRequest,
    attachment: (Option<String>, Option<String>),
    created_by: i64,
    on_behalf: bool,
) -> ApiResult<i64> {
    let now = fmt_ts(state.clock.now());
    let status = if on_behalf { "approved" } else { "pending" };
    Ok(sqlx::query_scalar(
        "INSERT INTO requests (employee_id, kind, status, leave_type_id, start_date, end_date, days, start_min, end_min,
            amount, category_id, reason, attachment_path, attachment_name, over_quota, created_by, on_behalf,
            decided_by, decided_at, created_at, updated_at, payload)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?) RETURNING id",
    )
    .bind(employee_id)
    .bind(&r.kind)
    .bind(status)
    .bind(r.leave_type_id)
    .bind(fmt_date(r.start))
    .bind(fmt_date(r.end))
    .bind(r.days)
    .bind(r.start_min)
    .bind(r.end_min)
    .bind(r.amount)
    .bind(r.category_id)
    .bind(&r.reason)
    .bind(attachment.0)
    .bind(attachment.1)
    .bind(r.over_quota)
    .bind(created_by)
    .bind(on_behalf)
    .bind(on_behalf.then_some(created_by))
    .bind(on_behalf.then(|| now.clone()))
    .bind(&now)
    .bind(&now)
    .bind(r.payload.as_ref().map(Value::to_string))
    .fetch_one(&state.db)
    .await?)
}

/// Employee asks to change their own contact or bank data (v1.1). Only the
/// fields in `PROFILE_FIELDS` are accepted; anything else is for the admin.
async fn validate_profile(
    state: &AppState,
    employee_id: i64,
    form: &files::Form,
) -> ApiResult<NewRequest> {
    use crate::routes::employees::{PROFILE_FIELDS, clean_profile_value, current_profile};
    let allowed =
        |k: &str| matches!(k, "kind" | "reason") || PROFILE_FIELDS.iter().any(|(f, _)| *f == k);
    if !form.fields.keys().all(|k| allowed(k)) {
        return Err(ApiError::validation("kind", "request.field_not_allowed"));
    }
    let current = current_profile(&state.db, employee_id).await?;
    let mut changes = serde_json::Map::new();
    for ((field, max), from) in PROFILE_FIELDS.iter().zip(current) {
        let Some(raw) = form.fields.get(*field) else {
            continue;
        };
        let to = clean_profile_value(field, *max, raw)?;
        // The phone may be the only way to sign in; only an admin can remove it.
        if *field == "phone" && to.is_none() {
            return Err(ApiError::required("phone"));
        }
        if to != from {
            changes.insert(field.to_string(), json!({ "from": from, "to": to }));
        }
    }
    if changes.is_empty() {
        return Err(ApiError::validation("kind", "request.no_changes"));
    }
    let reason = optional_text(form.text("reason"), "reason", 1000)?.unwrap_or_default();
    let today = local_date(state.clock.now(), &business(&state.db).await?.timezone);
    Ok(NewRequest {
        kind: "profile".into(),
        leave_type_id: None,
        start: today,
        end: today,
        start_min: None,
        end_min: None,
        amount: None,
        category_id: None,
        reason,
        days: 0,
        over_quota: false,
        balance: None,
        payload: Some(json!({ "changes": changes })),
    })
}

/// Employee asks to fix one side of a past day's attendance (v1.1).
async fn validate_correction(
    state: &AppState,
    employee_id: i64,
    form: &files::Form,
) -> ApiResult<NewRequest> {
    let biz = business(&state.db).await?;
    let today = local_date(state.clock.now(), &biz.timezone);
    let date = parse_date(field(form, "work_date").ok_or(ApiError::required("work_date"))?)
        .ok_or(ApiError::invalid("work_date"))?;
    crate::rules::attendance::correction_window(date, today)
        .map_err(|code| ApiError::validation("work_date", code))?;
    let which = field(form, "which").unwrap_or_default();
    if !matches!(which, "in" | "out") {
        return Err(ApiError::invalid("which"));
    }
    let minute = parse_hm(field(form, "time").ok_or(ApiError::required("time"))?)
        .ok_or(ApiError::invalid("time"))?;
    let reason = required_text(form.text("reason").unwrap_or_default(), "reason", 1000)?;
    let (rec_in, rec_out) =
        crate::routes::attendance::recorded_minutes(&state.db, &biz.timezone, employee_id, date)
            .await?;
    let (in_min, out_min) = if which == "in" {
        (Some(minute), rec_out)
    } else {
        (rec_in, Some(minute))
    };
    if in_min.is_none() {
        return Err(ApiError::validation("which", "attendance.out_without_in"));
    }
    let pending: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM requests WHERE employee_id = ? AND kind = 'correction' AND status = 'pending' AND start_date = ?",
    )
    .bind(employee_id)
    .bind(fmt_date(date))
    .fetch_one(&state.db)
    .await?;
    if pending > 0 {
        return Err(ApiError::validation("work_date", "request.overlap"));
    }
    Ok(NewRequest {
        kind: "correction".into(),
        leave_type_id: None,
        start: date,
        end: date,
        start_min: in_min.map(i64::from),
        end_min: out_min.map(i64::from),
        amount: None,
        category_id: None,
        reason,
        days: 0,
        over_quota: false,
        balance: None,
        payload: Some(
            json!({ "which": which, "recorded": { "in_min": rec_in, "out_min": rec_out } }),
        ),
    })
}

async fn create_mine(
    State(state): State<AppState>,
    emp: EmployeeUser,
    mp: Multipart,
) -> ApiResult<Json<Value>> {
    let mut form = files::read_form(mp, files::MAX_DOCUMENT).await?;
    let r = match field(&form, "kind") {
        Some("correction") => validate_correction(&state, emp.employee_id, &form).await?,
        Some("profile") => validate_profile(&state, emp.employee_id, &form).await?,
        _ => validate(&state.db, emp.employee_id, &form, None).await?,
    };
    let att = store_attachment(&state, &mut form).await?;
    let id = insert(&state, emp.employee_id, &r, att, emp.user.id, false).await?;
    let now = state.clock.now();
    let mut conn = state.db.acquire().await?;
    activity::notify_admins(
        &mut conn,
        now,
        Some(emp.user.id),
        "request_new",
        json!({ "name": emp.user.name, "kind": r.kind, "over_quota": r.over_quota }),
        Some(&format!("/requests?id={id}")),
    )
    .await?;
    Ok(Json(
        json!({ "id": id, "days": r.days, "over_quota": r.over_quota, "balance": r.balance }),
    ))
}

/// Dry-run for the form: days, balance and over-quota warning.
async fn preview(
    State(state): State<AppState>,
    user: CurrentUser,
    mp: Multipart,
) -> ApiResult<Json<Value>> {
    let form = files::read_form(mp, files::MAX_DOCUMENT).await?;
    let employee_id = match field(&form, "employee_id") {
        Some(v) if user.is_admin => v.parse().map_err(|_| ApiError::invalid("employee_id"))?,
        _ => user.employee_id.ok_or(ApiError::forbidden())?,
    };
    let r = validate(&state.db, employee_id, &form, None).await?;
    Ok(Json(
        json!({ "days": r.days, "over_quota": r.over_quota, "balance": r.balance }),
    ))
}

async fn create_on_behalf(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    mp: Multipart,
) -> ApiResult<Json<Value>> {
    let mut form = files::read_form(mp, files::MAX_DOCUMENT).await?;
    let employee_id: i64 = field(&form, "employee_id")
        .ok_or(ApiError::required("employee_id"))?
        .parse()
        .map_err(|_| ApiError::invalid("employee_id"))?;
    let user_id: i64 =
        sqlx::query_scalar("SELECT user_id FROM employees WHERE id = ? AND active = 1")
            .bind(employee_id)
            .fetch_optional(&state.db)
            .await?
            .ok_or(ApiError::invalid("employee_id"))?;
    let r = validate(&state.db, employee_id, &form, None).await?;
    let att = store_attachment(&state, &mut form).await?;
    let id = insert(&state, employee_id, &r, att, admin.id, true).await?;
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    activity::log(&mut tx, now, Some(admin.id), "request.created_on_behalf", Some(("request", id)),
        json!({ "employee_id": employee_id, "kind": r.kind, "start_date": fmt_date(r.start), "end_date": fmt_date(r.end), "amount": r.amount })).await?;
    activity::notify(
        &mut tx,
        now,
        user_id,
        "request_on_behalf",
        json!({ "kind": r.kind }),
        Some(&format!("/me/requests/{id}")),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(
        json!({ "id": id, "days": r.days, "over_quota": r.over_quota }),
    ))
}

async fn cancel_mine(
    State(state): State<AppState>,
    emp: EmployeeUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let now = fmt_ts(state.clock.now());
    let r = sqlx::query("UPDATE requests SET status = 'cancelled', updated_at = ? WHERE id = ? AND employee_id = ? AND status = 'pending'")
        .bind(&now)
        .bind(id)
        .bind(emp.employee_id)
        .execute(&state.db)
        .await?;
    if r.rows_affected() == 0 {
        return Err(ApiError::conflict("request.not_pending"));
    }
    Ok(ok())
}

// ---- Deciding ---------------------------------------------------------------

#[derive(Deserialize, Default)]
struct DecisionBody {
    note: Option<String>,
}

async fn decide(
    state: &AppState,
    admin: &CurrentUser,
    id: i64,
    approve: bool,
    note: Option<String>,
) -> ApiResult<Json<Value>> {
    let note = optional_text(note.as_deref(), "note", 500)?;
    let row = row_by_id(&state.db, id).await?;
    if row.status != "pending" {
        return Err(ApiError::conflict("request.not_pending"));
    }
    let user_id: i64 = sqlx::query_scalar("SELECT user_id FROM employees WHERE id = ?")
        .bind(row.employee_id)
        .fetch_one(&state.db)
        .await?;
    let now = state.clock.now();
    let status = if approve { "approved" } else { "rejected" };
    // Read what an approval changes before the transaction starts.
    let correction = if approve && row.kind == "correction" {
        let biz = business(&state.db).await?;
        let date = parse_date(&row.start_date).ok_or_else(ApiError::internal)?;
        // Only the side the employee asked about changes; the other side is
        // read now, so an admin fix made after the request is kept.
        let (rec_in, rec_out) = crate::routes::attendance::recorded_minutes(
            &state.db,
            &biz.timezone,
            row.employee_id,
            date,
        )
        .await?;
        let which = row
            .payload
            .as_ref()
            .and_then(|p| p.0["which"].as_str().map(String::from));
        let (in_min, out_min) = match which.as_deref() {
            Some("in") => (row.start_min.map(|v| v as i32), rec_out),
            Some("out") => (rec_in, row.end_min.map(|v| v as i32)),
            _ => return Err(ApiError::internal()),
        };
        Some(
            crate::routes::attendance::prepare_correction(
                &state.db,
                &biz,
                row.employee_id,
                date,
                in_min,
                out_min,
            )
            .await?,
        )
    } else {
        None
    };
    let mut tx = state.db.begin().await?;
    if let Some(c) = &correction {
        crate::routes::attendance::write_correction(&mut tx, c, admin.id, &row.reason, now).await?;
    }
    if approve && row.kind == "profile" {
        let changes = row
            .payload
            .as_ref()
            .and_then(|p| p.0["changes"].as_object().cloned())
            .unwrap_or_default();
        // A failure (phone taken since) drops the transaction: the request stays pending.
        crate::routes::employees::apply_profile(&mut tx, row.employee_id, &changes).await?;
        activity::log(
            &mut tx,
            now,
            Some(admin.id),
            "employee.updated",
            Some(("employee", row.employee_id)),
            json!({ "request_id": id, "changes": changes }),
        )
        .await?;
    }
    let done = sqlx::query("UPDATE requests SET status = ?, decided_by = ?, decided_at = ?, decision_note = ?, updated_at = ? WHERE id = ? AND status = 'pending'")
        .bind(status)
        .bind(admin.id)
        .bind(fmt_ts(now))
        .bind(&note)
        .bind(fmt_ts(now))
        .bind(id)
        .execute(&mut *tx)
        .await?;
    if done.rows_affected() != 1 {
        // Another admin decided it meanwhile; drop everything this call wrote.
        return Err(ApiError::conflict("request.not_pending"));
    }
    activity::log(&mut tx, now, Some(admin.id), if approve { "request.approved" } else { "request.rejected" },
        Some(("request", id)), json!({ "employee_id": row.employee_id, "kind": row.kind, "note": note, "over_quota": row.over_quota })).await?;
    activity::notify(
        &mut tx,
        now,
        user_id,
        if approve {
            "request_approved"
        } else {
            "request_rejected"
        },
        json!({ "kind": row.kind, "start_date": row.start_date }),
        Some(&format!("/me/requests/{id}")),
    )
    .await?;
    tx.commit().await?;
    Ok(ok())
}

async fn approve(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<i64>,
    JsonBody(body): JsonBody<DecisionBody>,
) -> ApiResult<Json<Value>> {
    decide(&state, &admin, id, true, body.note).await
}

async fn reject(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<i64>,
    JsonBody(body): JsonBody<DecisionBody>,
) -> ApiResult<Json<Value>> {
    decide(&state, &admin, id, false, body.note).await
}

/// Admin undoes an approved request (05.3). Leave balance follows, since it is
/// computed from approved requests.
async fn cancel_approved(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<i64>,
    JsonBody(body): JsonBody<DecisionBody>,
) -> ApiResult<Json<Value>> {
    let note = required_text(body.note.as_deref().unwrap_or(""), "note", 500)?;
    let row = row_by_id(&state.db, id).await?;
    if row.status != "approved" {
        return Err(ApiError::conflict("request.not_approved"));
    }
    if row.paid_at.is_some() {
        return Err(ApiError::conflict("request.paid"));
    }
    let user_id: i64 = sqlx::query_scalar("SELECT user_id FROM employees WHERE id = ?")
        .bind(row.employee_id)
        .fetch_one(&state.db)
        .await?;
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    sqlx::query("UPDATE requests SET status = 'cancelled', decided_by = ?, decided_at = ?, decision_note = ?, updated_at = ? WHERE id = ? AND status = 'approved'")
        .bind(admin.id)
        .bind(fmt_ts(now))
        .bind(&note)
        .bind(fmt_ts(now))
        .bind(id)
        .execute(&mut *tx)
        .await?;
    activity::log(&mut tx, now, Some(admin.id), "request.cancelled", Some(("request", id)),
        json!({ "employee_id": row.employee_id, "kind": row.kind, "note": note, "approval_note": row.decision_note })).await?;
    activity::notify(
        &mut tx,
        now,
        user_id,
        "request_cancelled",
        json!({ "kind": row.kind, "start_date": row.start_date }),
        Some(&format!("/me/requests/{id}")),
    )
    .await?;
    tx.commit().await?;
    Ok(ok())
}

#[derive(Deserialize, Default)]
struct PaidBody {
    paid: Option<bool>,
}

async fn mark_paid(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<i64>,
    JsonBody(body): JsonBody<PaidBody>,
) -> ApiResult<Json<Value>> {
    let paid = body.paid.unwrap_or(true);
    let row = row_by_id(&state.db, id).await?;
    if row.kind != "reimbursement" || row.status != "approved" {
        return Err(ApiError::conflict("request.not_payable"));
    }
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    sqlx::query("UPDATE requests SET paid_at = ?, paid_by = ?, updated_at = ? WHERE id = ?")
        .bind(paid.then(|| fmt_ts(now)))
        .bind(paid.then_some(admin.id))
        .bind(fmt_ts(now))
        .bind(id)
        .execute(&mut *tx)
        .await?;
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        if paid {
            "request.paid"
        } else {
            "request.unpaid"
        },
        Some(("request", id)),
        json!({ "amount": row.amount }),
    )
    .await?;
    tx.commit().await?;
    Ok(ok())
}

async fn attachment(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<i64>,
) -> ApiResult<Response> {
    let (emp, path, name): (i64, Option<String>, Option<String>) = sqlx::query_as(
        "SELECT employee_id, attachment_path, attachment_name FROM requests WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(ApiError::not_found)?;
    can_view(&user, emp)?;
    let path = path.ok_or_else(ApiError::not_found)?;
    files::serve(&state.files_dir(), &path, name.as_deref()).await
}
