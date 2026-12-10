//! Manual payroll: monthly periods, per-employee amounts, reference notes,
//! publish/reopen, payslips (+ PDF) and spreadsheet export.

use std::collections::HashMap;

use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderValue, header};
use axum::response::Response;
use axum::routing::{get, post, put};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::SqlitePool;

use crate::AppState;
use crate::activity;
use crate::auth::{AdminUser, CurrentUser, EmployeeUser};
use crate::error::{ApiError, ApiResult};
use crate::extract::{JsonBody, optional_text};
use crate::routes::attendance::{Counts, monthly_rows};
use crate::routes::employees::can_view;
use crate::routes::{business, ok};
use crate::rules::payroll::{Line, take_home, valid_amount};
use crate::timeutil::{fmt_ts, local_date, month_bounds};
use crate::xlsx::{self, Cell};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/payroll/periods", get(list_periods).post(open_period))
        .route("/payroll/periods/{id}", get(period_detail))
        .route("/payroll/periods/{id}/items/{employee_id}", put(save_item))
        .route("/payroll/periods/{id}/copy-previous", post(copy_previous))
        .route("/payroll/periods/{id}/publish", post(publish))
        .route("/payroll/periods/{id}/reopen", post(reopen))
        .route("/payroll/periods/{id}/export", get(export))
        .route("/payroll/periods/{id}/slips/{employee_id}", get(slip))
        .route(
            "/payroll/periods/{id}/slips/{employee_id}/pdf",
            get(slip_pdf),
        )
        .route("/me/payslips", get(my_payslips))
}

#[derive(Serialize, sqlx::FromRow, Clone)]
struct Period {
    id: i64,
    year: i64,
    month: i64,
    status: String,
    published_at: Option<String>,
    published_by_name: Option<String>,
    reopened_at: Option<String>,
    reopened_by_name: Option<String>,
}

const PERIOD_SELECT: &str = "SELECT p.id, p.year, p.month, p.status, p.published_at, pu.name AS published_by_name,
    p.reopened_at, ru.name AS reopened_by_name
    FROM payroll_periods p LEFT JOIN users pu ON pu.id = p.published_by LEFT JOIN users ru ON ru.id = p.reopened_by";

async fn period(db: &SqlitePool, id: i64) -> ApiResult<Period> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{PERIOD_SELECT} WHERE p.id = ?"
    )))
    .bind(id)
    .fetch_optional(db)
    .await?
    .ok_or_else(ApiError::not_found)
}

fn ym(p: &Period) -> String {
    format!("{}-{:02}", p.year, p.month)
}

// ---- Periods ----------------------------------------------------------------

async fn list_periods(
    State(state): State<AppState>,
    AdminUser(_): AdminUser,
) -> ApiResult<Json<Value>> {
    let periods: Vec<Period> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{PERIOD_SELECT} ORDER BY p.year DESC, p.month DESC"
    )))
    .fetch_all(&state.db)
    .await?;
    let totals: HashMap<i64, (i64, i64)> = sqlx::query_as::<_, (i64, i64, i64)>(
        "SELECT period_id, count(*), coalesce(sum(take_home), 0) FROM payroll_items GROUP BY period_id",
    )
    .fetch_all(&state.db)
    .await?
    .into_iter()
    .map(|(p, n, t)| (p, (n, t)))
    .collect();
    let active: i64 = sqlx::query_scalar("SELECT count(*) FROM employees WHERE active = 1")
        .fetch_one(&state.db)
        .await?;
    let rows: Vec<Value> = periods
        .iter()
        .map(|p| {
            let (filled, total) = totals.get(&p.id).copied().unwrap_or((0, 0));
            json!({ "period": p, "filled": filled, "employees": if p.status == "published" { filled } else { active }, "total_take_home": total })
        })
        .collect();
    // Suggest the month after the newest period, or the current month.
    let biz = business(&state.db).await?;
    let today = local_date(state.clock.now(), &biz.timezone);
    let next = match periods.first() {
        Some(p) if p.month == 12 => (p.year + 1, 1),
        Some(p) => (p.year, p.month + 1),
        None => (today.year() as i64, today.month() as i64),
    };
    Ok(Json(
        json!({ "rows": rows, "next": { "year": next.0, "month": next.1 } }),
    ))
}

#[derive(Deserialize)]
struct OpenBody {
    year: i64,
    month: i64,
}

async fn open_period(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    JsonBody(b): JsonBody<OpenBody>,
) -> ApiResult<Json<Value>> {
    if !(2000..=2100).contains(&b.year) || !(1..=12).contains(&b.month) {
        return Err(ApiError::invalid("month"));
    }
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO payroll_periods (year, month, created_at) VALUES (?, ?, ?) RETURNING id",
    )
    .bind(b.year)
    .bind(b.month)
    .bind(fmt_ts(now))
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| match &e {
        sqlx::Error::Database(d) if d.is_unique_violation() => {
            ApiError::conflict("payroll.period_exists")
        }
        _ => e.into(),
    })?;
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "payroll.opened",
        Some(("payroll_period", id)),
        json!({ "year": b.year, "month": b.month }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "id": id })))
}

#[derive(Serialize, sqlx::FromRow)]
struct Item {
    employee_id: i64,
    base_salary: i64,
    allowances: sqlx::types::Json<Vec<Line>>,
    deductions: sqlx::types::Json<Vec<Line>>,
    take_home: i64,
    note: String,
    updated_at: String,
}

async fn items(db: &SqlitePool, period_id: i64) -> ApiResult<HashMap<i64, Item>> {
    let rows: Vec<Item> = sqlx::query_as(
        "SELECT employee_id, base_salary, allowances, deductions, take_home, note, updated_at FROM payroll_items WHERE period_id = ?",
    )
    .bind(period_id)
    .fetch_all(db)
    .await?;
    Ok(rows.into_iter().map(|i| (i.employee_id, i)).collect())
}

/// Reference notes: information only, never used in amounts.
#[derive(Serialize, Default)]
struct Notes {
    attendance: Counts,
    overtime_minutes: i64,
    unpaid_reimbursement: i64,
}

async fn notes(state: &AppState, p: &Period) -> ApiResult<HashMap<i64, Notes>> {
    let (_, _, rows) = monthly_rows(state, Some(&ym(p)), None).await?;
    let mut map: HashMap<i64, Notes> = rows
        .into_iter()
        .map(|(e, c)| {
            (
                e.id,
                Notes {
                    attendance: c,
                    ..Default::default()
                },
            )
        })
        .collect();
    let (start, end) = month_bounds(p.year as i32, p.month as u8).ok_or_else(ApiError::internal)?;
    let ot: Vec<(i64, i64)> = sqlx::query_as(
        "SELECT employee_id, sum(((end_min - start_min) % 1440 + 1440) % 1440) FROM requests
         WHERE kind = 'overtime' AND status = 'approved' AND start_date BETWEEN ? AND ? GROUP BY employee_id",
    )
    .bind(crate::timeutil::fmt_date(start))
    .bind(crate::timeutil::fmt_date(end))
    .fetch_all(&state.db)
    .await?;
    for (e, m) in ot {
        map.entry(e).or_default().overtime_minutes = m;
    }
    let unpaid: Vec<(i64, i64)> = sqlx::query_as(
        "SELECT employee_id, sum(amount) FROM requests WHERE kind = 'reimbursement' AND status = 'approved'
         AND paid_at IS NULL AND start_date <= ? GROUP BY employee_id",
    )
    .bind(crate::timeutil::fmt_date(end))
    .fetch_all(&state.db)
    .await?;
    for (e, a) in unpaid {
        map.entry(e).or_default().unpaid_reimbursement = a;
    }
    Ok(map)
}

#[derive(Deserialize)]
struct DetailQuery {
    location_id: Option<i64>,
}

async fn period_detail(
    State(state): State<AppState>,
    AdminUser(_): AdminUser,
    Path(id): Path<i64>,
    Query(q): Query<DetailQuery>,
) -> ApiResult<Json<Value>> {
    let p = period(&state.db, id).await?;
    let mut items = items(&state.db, id).await?;
    let mut notes = notes(&state, &p).await?;
    // Active employees, plus anyone who already has a line (e.g. left mid-month).
    let emps: Vec<(i64, String, String, bool, i64, bool)> = sqlx::query_as(
        "SELECT e.id, u.name, e.position, e.photo_path IS NOT NULL, e.location_id, e.active FROM employees e JOIN users u ON u.id = e.user_id
         WHERE (e.active = 1 OR e.id IN (SELECT employee_id FROM payroll_items WHERE period_id = ?1))
           AND (?2 IS NULL OR e.location_id = ?2)
         ORDER BY u.name COLLATE NOCASE",
    )
    .bind(id)
    .bind(q.location_id)
    .fetch_all(&state.db)
    .await?;
    let (mut base, mut plus, mut minus, mut net, mut unfilled) = (0, 0, 0, 0, 0);
    let draft = p.status == "draft";
    let emps: Vec<_> = emps
        .into_iter()
        .filter(|e| draft || items.contains_key(&e.0))
        .collect();
    let rows: Vec<Value> = emps
        .into_iter()
        .map(|(eid, name, position, has_photo, _, active)| {
            let item = items.remove(&eid);
            match &item {
                Some(i) => {
                    base += i.base_salary;
                    plus += i.allowances.iter().map(|l| l.amount).sum::<i64>();
                    minus += i.deductions.iter().map(|l| l.amount).sum::<i64>();
                    net += i.take_home;
                }
                None => unfilled += 1,
            }
            json!({ "employee_id": eid, "name": name, "position": position, "has_photo": has_photo, "active": active,
                    "item": item, "notes": notes.remove(&eid).unwrap_or_default() })
        })
        .collect();
    Ok(Json(json!({
        "period": p, "rows": rows,
        "totals": { "base_salary": base, "allowances": plus, "deductions": minus, "take_home": net, "unfilled": unfilled },
    })))
}

// ---- Editing ----------------------------------------------------------------

#[derive(Deserialize)]
struct ItemBody {
    base_salary: i64,
    #[serde(default)]
    allowances: Vec<Line>,
    #[serde(default)]
    deductions: Vec<Line>,
    note: Option<String>,
}

fn clean(lines: Vec<Line>, field: &'static str) -> ApiResult<Vec<Line>> {
    if lines.len() > 30 {
        return Err(ApiError::invalid(field));
    }
    lines
        .into_iter()
        .filter(|l| !(l.label.trim().is_empty() && l.amount == 0))
        .map(|l| {
            let label = l.label.trim().to_string();
            if label.is_empty() {
                return Err(ApiError::validation(field, "payroll.line_label_required"));
            }
            if label.chars().count() > 60 || !valid_amount(l.amount) {
                return Err(ApiError::invalid(field));
            }
            Ok(Line {
                label,
                amount: l.amount,
            })
        })
        .collect()
}

async fn save_item(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path((id, employee_id)): Path<(i64, i64)>,
    JsonBody(b): JsonBody<ItemBody>,
) -> ApiResult<Json<Value>> {
    let p = period(&state.db, id).await?;
    if p.status != "draft" {
        return Err(ApiError::conflict("payroll.published"));
    }
    if !valid_amount(b.base_salary) {
        return Err(ApiError::invalid("base_salary"));
    }
    let found: Option<i64> = sqlx::query_scalar("SELECT id FROM employees WHERE id = ?")
        .bind(employee_id)
        .fetch_optional(&state.db)
        .await?;
    found.ok_or(ApiError::invalid("employee_id"))?;
    let allowances = clean(b.allowances, "allowances")?;
    let deductions = clean(b.deductions, "deductions")?;
    let net = take_home(b.base_salary, &allowances, &deductions);
    let note = optional_text(b.note.as_deref(), "note", 500)?.unwrap_or_default();
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    sqlx::query(
        "INSERT INTO payroll_items (period_id, employee_id, base_salary, allowances, deductions, take_home, note, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)
         ON CONFLICT (period_id, employee_id) DO UPDATE SET base_salary = excluded.base_salary, allowances = excluded.allowances,
            deductions = excluded.deductions, take_home = excluded.take_home, note = excluded.note, updated_at = excluded.updated_at",
    )
    .bind(id)
    .bind(employee_id)
    .bind(b.base_salary)
    .bind(sqlx::types::Json(&allowances))
    .bind(sqlx::types::Json(&deductions))
    .bind(net)
    .bind(&note)
    .bind(fmt_ts(now))
    .execute(&mut *tx)
    .await?;
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "payroll.item_saved",
        Some(("payroll_period", id)),
        json!({ "employee_id": employee_id, "take_home": net }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "take_home": net })))
}

/// Fill empty rows with last month's amounts (rows already filled are kept).
async fn copy_previous(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let p = period(&state.db, id).await?;
    if p.status != "draft" {
        return Err(ApiError::conflict("payroll.published"));
    }
    let (py, pm) = if p.month == 1 {
        (p.year - 1, 12)
    } else {
        (p.year, p.month - 1)
    };
    let prev: Option<i64> =
        sqlx::query_scalar("SELECT id FROM payroll_periods WHERE year = ? AND month = ?")
            .bind(py)
            .bind(pm)
            .fetch_optional(&state.db)
            .await?;
    let prev = prev.ok_or(ApiError::conflict("payroll.no_previous"))?;
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    let r = sqlx::query(
        "INSERT INTO payroll_items (period_id, employee_id, base_salary, allowances, deductions, take_home, note, updated_at)
         SELECT ?1, i.employee_id, i.base_salary, i.allowances, i.deductions, i.take_home, '', ?2 FROM payroll_items i
         JOIN employees e ON e.id = i.employee_id
         WHERE i.period_id = ?3 AND e.active = 1
         ON CONFLICT (period_id, employee_id) DO NOTHING",
    )
    .bind(id)
    .bind(fmt_ts(now))
    .bind(prev)
    .execute(&mut *tx)
    .await?;
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "payroll.copied",
        Some(("payroll_period", id)),
        json!({ "rows": r.rows_affected() }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "copied": r.rows_affected() })))
}

async fn publish(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let p = period(&state.db, id).await?;
    if p.status != "draft" {
        return Err(ApiError::conflict("payroll.published"));
    }
    let users: Vec<i64> = sqlx::query_scalar(
        "SELECT e.user_id FROM payroll_items i JOIN employees e ON e.id = i.employee_id WHERE i.period_id = ?",
    )
    .bind(id)
    .fetch_all(&state.db)
    .await?;
    if users.is_empty() {
        return Err(ApiError::conflict("payroll.empty"));
    }
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    sqlx::query("UPDATE payroll_periods SET status = 'published', published_at = ?, published_by = ? WHERE id = ?")
        .bind(fmt_ts(now))
        .bind(admin.id)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    let kind = if p.reopened_at.is_some() {
        "payslip_corrected"
    } else {
        "payslip_published"
    };
    for u in &users {
        activity::notify(
            &mut tx,
            now,
            *u,
            kind,
            json!({ "year": p.year, "month": p.month }),
            Some(&format!("/me/payslips/{id}")),
        )
        .await?;
    }
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "payroll.published",
        Some(("payroll_period", id)),
        json!({ "slips": users.len() }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "slips": users.len() })))
}

async fn reopen(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let p = period(&state.db, id).await?;
    if p.status != "published" {
        return Err(ApiError::conflict("payroll.not_published"));
    }
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    sqlx::query("UPDATE payroll_periods SET status = 'draft', reopened_at = ?, reopened_by = ? WHERE id = ?")
        .bind(fmt_ts(now))
        .bind(admin.id)
        .bind(id)
        .execute(&mut *tx)
        .await?;
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "payroll.reopened",
        Some(("payroll_period", id)),
        json!({ "year": p.year, "month": p.month }),
    )
    .await?;
    tx.commit().await?;
    Ok(ok())
}

// ---- Payslips ---------------------------------------------------------------

#[derive(Serialize, sqlx::FromRow)]
struct MySlip {
    period_id: i64,
    year: i64,
    month: i64,
    take_home: i64,
    published_at: Option<String>,
    corrected: bool,
}

async fn my_payslips(
    State(state): State<AppState>,
    emp: EmployeeUser,
) -> ApiResult<Json<Vec<MySlip>>> {
    Ok(Json(
        sqlx::query_as(
            "SELECT p.id AS period_id, p.year, p.month, i.take_home, p.published_at, p.reopened_at IS NOT NULL AS corrected
             FROM payroll_items i JOIN payroll_periods p ON p.id = i.period_id
             WHERE i.employee_id = ? AND p.status = 'published' ORDER BY p.year DESC, p.month DESC",
        )
        .bind(emp.employee_id)
        .fetch_all(&state.db)
        .await?,
    ))
}

/// Employees see their own slip once published; admins see any slip.
async fn load_slip(
    state: &AppState,
    user: &CurrentUser,
    id: i64,
    employee_id: i64,
) -> ApiResult<(Period, Item, Value)> {
    can_view(user, employee_id)?;
    let p = period(&state.db, id).await?;
    if p.status != "published" && !user.is_admin {
        return Err(ApiError::not_found());
    }
    let item = items(&state.db, id)
        .await?
        .remove(&employee_id)
        .ok_or_else(ApiError::not_found)?;
    let emp: (String, String, Option<String>, String) = sqlx::query_as(
        "SELECT u.name, e.position, e.employee_no, l.name FROM employees e JOIN users u ON u.id = e.user_id
         JOIN locations l ON l.id = e.location_id WHERE e.id = ?",
    )
    .bind(employee_id)
    .fetch_one(&state.db)
    .await?;
    let info =
        json!({ "name": emp.0, "position": emp.1, "employee_no": emp.2, "location_name": emp.3 });
    Ok((p, item, info))
}

async fn slip(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, employee_id)): Path<(i64, i64)>,
) -> ApiResult<Json<Value>> {
    let (p, item, info) = load_slip(&state, &user, id, employee_id).await?;
    let biz = business(&state.db).await?;
    Ok(Json(
        json!({ "period": p, "item": item, "employee": info, "business_name": biz.name }),
    ))
}

#[derive(Deserialize)]
struct LangQuery {
    lang: Option<String>,
}

const MONTHS_ID: [&str; 12] = [
    "Januari",
    "Februari",
    "Maret",
    "April",
    "Mei",
    "Juni",
    "Juli",
    "Agustus",
    "September",
    "Oktober",
    "November",
    "Desember",
];
const MONTHS_EN: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// `Rp4.350.000` (id) or `Rp4,350,000` (en).
pub fn rupiah(v: i64, en: bool) -> String {
    let digits = v.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(if en { ',' } else { '.' });
        }
        out.push(ch);
    }
    format!("{}Rp{out}", if v < 0 { "-" } else { "" })
}

async fn slip_pdf(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, employee_id)): Path<(i64, i64)>,
    Query(q): Query<LangQuery>,
) -> ApiResult<Response> {
    let (p, item, info) = load_slip(&state, &user, id, employee_id).await?;
    let biz = business(&state.db).await?;
    let en = q.lang.as_deref() == Some("en");
    let month = if en { MONTHS_EN } else { MONTHS_ID }[(p.month - 1) as usize];
    let period_s = format!("{month} {}", p.year);
    let lines = |l: &Vec<Line>| {
        l.iter()
            .map(|l| (l.label.clone(), rupiah(l.amount, en)))
            .collect::<Vec<_>>()
    };
    let mut header = vec![
        (
            if en { "Name" } else { "Nama" },
            info["name"].as_str().unwrap_or_default().to_string(),
        ),
        (
            if en { "Position" } else { "Jabatan" },
            info["position"].as_str().unwrap_or_default().to_string(),
        ),
        (
            if en { "Location" } else { "Lokasi" },
            info["location_name"]
                .as_str()
                .unwrap_or_default()
                .to_string(),
        ),
    ];
    if let Some(no) = info["employee_no"].as_str() {
        header.push((
            if en { "Employee no." } else { "No. induk" },
            no.to_string(),
        ));
    }
    let base_label = if en { "Base salary" } else { "Gaji pokok" };
    let bytes = crate::pdf::payslip(&crate::pdf::Slip {
        business: &biz.name,
        title: if en { "Payslip" } else { "Slip gaji" },
        period: &period_s,
        header,
        sections: vec![
            (
                if en { "Pay" } else { "Gaji" },
                vec![(base_label.to_string(), rupiah(item.base_salary, en))],
            ),
            (
                if en { "Allowances" } else { "Tunjangan" },
                lines(&item.allowances),
            ),
            (
                if en { "Deductions" } else { "Potongan" },
                lines(&item.deductions),
            ),
        ],
        total: (
            if en { "Take-home pay" } else { "Gaji diterima" },
            rupiah(item.take_home, en),
        ),
        note: (!item.note.is_empty()).then(|| item.note.clone()),
        footer: if en {
            "Made with HAILY"
        } else {
            "Dibuat dengan HAILY"
        },
    });
    let mut res = Response::new(Body::from(bytes));
    let h = res.headers_mut();
    h.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/pdf"),
    );
    h.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("private, no-store"),
    );
    let name = format!(
        "{}-{}-{:02}.pdf",
        if en { "payslip" } else { "slip-gaji" },
        p.year,
        p.month
    );
    if let Ok(v) = HeaderValue::from_str(&format!("attachment; filename=\"{name}\"")) {
        h.insert(header::CONTENT_DISPOSITION, v);
    }
    Ok(res)
}

async fn export(
    State(state): State<AppState>,
    AdminUser(_): AdminUser,
    Path(id): Path<i64>,
    Query(q): Query<LangQuery>,
) -> ApiResult<Response> {
    let p = period(&state.db, id).await?;
    let en = q.lang.as_deref() == Some("en");
    type Row = (String, String, String, i64, String, String, i64, String);
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT u.name, e.position, coalesce(e.bank_name, '') || ' ' || coalesce(e.bank_account, ''), i.base_salary,
                i.allowances, i.deductions, i.take_home, i.note
         FROM payroll_items i JOIN employees e ON e.id = i.employee_id JOIN users u ON u.id = e.user_id
         WHERE i.period_id = ? ORDER BY u.name COLLATE NOCASE",
    )
    .bind(id)
    .fetch_all(&state.db)
    .await?;
    let sum = |s: &str| {
        serde_json::from_str::<Vec<Line>>(s)
            .map(|l| l.iter().map(|x| x.amount).sum::<i64>())
            .unwrap_or(0)
    };
    let headers: [&str; 8] = if en {
        [
            "Name",
            "Position",
            "Bank account",
            "Base salary",
            "Allowances",
            "Deductions",
            "Take-home",
            "Note",
        ]
    } else {
        [
            "Nama",
            "Jabatan",
            "Rekening",
            "Gaji pokok",
            "Tunjangan",
            "Potongan",
            "Diterima",
            "Catatan",
        ]
    };
    let data: Vec<Vec<Cell>> = rows
        .into_iter()
        .map(|(n, pos, bank, base, a, d, net, note)| {
            vec![
                Cell::T(n),
                Cell::T(pos),
                Cell::T(bank.trim().to_string()),
                Cell::N(base),
                Cell::N(sum(&a)),
                Cell::N(sum(&d)),
                Cell::N(net),
                Cell::T(note),
            ]
        })
        .collect();
    let bytes = xlsx::build(if en { "Payroll" } else { "Gaji" }, &headers, &data)?;
    Ok(xlsx::response(
        bytes,
        &format!("{}-{}.xlsx", if en { "payroll" } else { "gaji" }, ym(&p)),
    ))
}

#[cfg(test)]
mod tests {
    use super::rupiah;

    #[test]
    fn formats_rupiah_per_locale() {
        assert_eq!(rupiah(4_350_000, false), "Rp4.350.000");
        assert_eq!(rupiah(4_350_000, true), "Rp4,350,000");
        assert_eq!(rupiah(0, false), "Rp0");
        assert_eq!(rupiah(-120_000, false), "-Rp120.000");
    }
}
