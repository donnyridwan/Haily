//! Attendance: clock in/out (selfie + GPS), history, daily and monthly recaps,
//! detail, corrections, Alfa, photo access, spreadsheet export.

use std::collections::HashMap;

use axum::extract::{Multipart, Path, Query, State};
use axum::response::Response;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{SqliteConnection, SqlitePool};
use time::{Date, Duration, OffsetDateTime};

use crate::AppState;
use crate::activity;
use crate::auth::{AdminUser, CurrentUser, EmployeeUser};
use crate::error::{ApiError, ApiResult};
use crate::extract::{JsonBody, required_text};
use crate::files;
use crate::routes::employees::can_view;
use crate::routes::schedule::{Planned, Planner};
use crate::routes::{Business, business};
use crate::rules::attendance::{
    self as rules, DAY, DayChoice, DayFacts, DayStatus, Fix, Place, Schedule, parse_hm,
};
use crate::timeutil::{
    at_local, fmt_date, fmt_ts, local_date, local_minutes, month_bounds, parse_date, parse_ts,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/me/today", get(today))
        .route("/me/clock", post(clock))
        .route("/me/clock/note", post(clock_note))
        .route("/me/attendance", get(my_month))
        .route("/attendance/daily", get(daily))
        .route("/attendance/monthly", get(monthly))
        .route("/attendance/export", get(export))
        .route("/attendance/employee/{id}", get(employee_month))
        .route("/attendance/records/{id}", get(record_detail))
        .route("/attendance/records/{id}/photo/{side}", get(record_photo))
        .route("/attendance/correct", post(correct))
        .route("/attendance/alfa", post(alfa))
}

// ---- Shared loading ---------------------------------------------------------

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Record {
    pub id: i64,
    pub employee_id: i64,
    pub work_date: String,
    pub shift_id: Option<i64>,
    pub sched_start_min: Option<i64>,
    pub sched_end_min: Option<i64>,
    pub in_at: Option<String>,
    pub in_lat: Option<f64>,
    pub in_lng: Option<f64>,
    pub in_accuracy_m: Option<f64>,
    pub in_distance_m: Option<f64>,
    pub in_flags: String,
    pub out_at: Option<String>,
    pub out_lat: Option<f64>,
    pub out_lng: Option<f64>,
    pub out_accuracy_m: Option<f64>,
    pub out_distance_m: Option<f64>,
    pub out_flags: String,
    pub late_minutes: i64,
    pub early_minutes: i64,
    pub unexcused: bool,
    pub corrected: bool,
    pub has_in_photo: bool,
    pub has_out_photo: bool,
    pub in_note: Option<String>,
    pub out_note: Option<String>,
}

const RECORD_SELECT: &str =
    "SELECT id, employee_id, work_date, shift_id, sched_start_min, sched_end_min,
    in_at, in_lat, in_lng, in_accuracy_m, in_distance_m, in_flags,
    out_at, out_lat, out_lng, out_accuracy_m, out_distance_m, out_flags,
    late_minutes, early_minutes, unexcused, corrected,
    in_photo IS NOT NULL AS has_in_photo, out_photo IS NOT NULL AS has_out_photo, in_note, out_note FROM attendance";

async fn records_between(
    db: &SqlitePool,
    start: Date,
    end: Date,
    employee: Option<i64>,
) -> ApiResult<HashMap<(i64, Date), Record>> {
    let sql = format!(
        "{RECORD_SELECT} WHERE work_date BETWEEN ? AND ? AND (? IS NULL OR employee_id = ?)"
    );
    let rows: Vec<Record> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(fmt_date(start))
        .bind(fmt_date(end))
        .bind(employee)
        .bind(employee)
        .fetch_all(db)
        .await?;
    Ok(rows
        .into_iter()
        .filter_map(|r| parse_date(&r.work_date).map(|d| ((r.employee_id, d), r)))
        .collect())
}

/// Approved leave and permits: employee -> list of (start, end, category).
pub async fn approved_leave(
    db: &SqlitePool,
    start: Date,
    end: Date,
) -> ApiResult<HashMap<i64, Vec<(Date, Date, String)>>> {
    let rows: Vec<(i64, String, String, String)> = sqlx::query_as(
        "SELECT r.employee_id, r.start_date, r.end_date, coalesce(t.category, 'permit') FROM requests r
         LEFT JOIN leave_types t ON t.id = r.leave_type_id
         WHERE r.kind IN ('leave', 'permit') AND r.status = 'approved' AND r.start_date <= ? AND r.end_date >= ?",
    )
    .bind(fmt_date(end))
    .bind(fmt_date(start))
    .fetch_all(db)
    .await?;
    let mut map: HashMap<i64, Vec<(Date, Date, String)>> = HashMap::new();
    for (e, s, en, c) in rows {
        if let (Some(s), Some(en)) = (parse_date(&s), parse_date(&en)) {
            map.entry(e).or_default().push((s, en, c));
        }
    }
    Ok(map)
}

fn leave_on(leave: &HashMap<i64, Vec<(Date, Date, String)>>, emp: i64, d: Date) -> Option<&str> {
    leave
        .get(&emp)?
        .iter()
        .find(|(s, e, _)| *s <= d && d <= *e)
        .map(|(_, _, c)| c.as_str())
}

/// Is the work day over (its shift ended, or the calendar day ended if not scheduled)?
fn day_over(d: Date, plan: &Planned, now: OffsetDateTime, tz: &str) -> bool {
    let end = match plan.schedule {
        Some(s) => at_local(d, s.end_rel(), tz),
        None => at_local(d, DAY, tz),
    };
    now >= end
}

pub struct DayView {
    pub status: DayStatus,
    pub missing_out: bool,
    pub flagged: bool,
}

fn view(
    d: Date,
    plan: &Planned,
    rec: Option<&Record>,
    leave: Option<&str>,
    now: OffsetDateTime,
    tz: &str,
) -> DayView {
    let today = local_date(now, tz);
    let over = day_over(d, plan, now, tz);
    let clocked_in = rec.is_some_and(|r| r.in_at.is_some());
    let status = rules::day_status(&DayFacts {
        scheduled: plan.schedule.is_some(),
        clocked_in,
        late_minutes: rec.map_or(0, |r| r.late_minutes as i32),
        unexcused: rec.is_some_and(|r| r.unexcused),
        leave_category: leave,
        past: over || d < today,
        future: d > today,
    });
    let missing_out = clocked_in && rec.is_some_and(|r| r.out_at.is_none()) && over;
    let flagged = rec.is_some_and(|r| !r.in_flags.is_empty() || !r.out_flags.is_empty());
    DayView {
        status,
        missing_out,
        flagged,
    }
}

// ---- Employee: today and clock in/out ---------------------------------------

#[derive(sqlx::FromRow, Serialize)]
struct MyLocation {
    id: i64,
    name: String,
    address: String,
    lat: Option<f64>,
    lng: Option<f64>,
    radius_m: i64,
}

async fn my_location(db: &SqlitePool, employee_id: i64) -> ApiResult<MyLocation> {
    Ok(sqlx::query_as(
        "SELECT l.id, l.name, l.address, l.lat, l.lng, l.radius_m FROM employees e JOIN locations l ON l.id = e.location_id WHERE e.id = ?",
    )
    .bind(employee_id)
    .fetch_one(db)
    .await?)
}

struct Situation {
    biz: Business,
    now: OffsetDateTime,
    today: Date,
    now_min: i32,
    plan_today: Planned,
    plan_yesterday: Planned,
    rec_today: Option<Record>,
    rec_yesterday: Option<Record>,
}

async fn situation(state: &AppState, employee_id: i64) -> ApiResult<Situation> {
    let biz = business(&state.db).await?;
    let now = state.clock.now();
    let today = local_date(now, &biz.timezone);
    let yesterday = today - Duration::days(1);
    let planner = Planner::load(&state.db, yesterday, today).await?;
    let mut recs = records_between(&state.db, yesterday, today, Some(employee_id)).await?;
    Ok(Situation {
        now_min: local_minutes(now, &biz.timezone),
        plan_today: planner.day(employee_id, today),
        plan_yesterday: planner.day(employee_id, yesterday),
        rec_today: recs.remove(&(employee_id, today)),
        rec_yesterday: recs.remove(&(employee_id, yesterday)),
        biz,
        now,
        today,
    })
}

fn open(r: &Option<Record>) -> bool {
    r.as_ref()
        .is_some_and(|r| r.in_at.is_some() && r.out_at.is_none())
}

fn open_overnight(r: &Option<Record>) -> bool {
    open(r)
        && r.as_ref()
            .is_some_and(|r| match (r.sched_start_min, r.sched_end_min) {
                (Some(s), Some(e)) => e <= s,
                _ => false,
            })
}

impl Situation {
    fn next_action(&self) -> (&'static str, DayChoice) {
        if let Some(day) =
            rules::clock_out_day(open_overnight(&self.rec_yesterday), open(&self.rec_today))
        {
            return ("out", day);
        }
        if self.rec_today.as_ref().is_some_and(|r| r.out_at.is_some()) {
            return ("done", DayChoice::Today);
        }
        let day = rules::clock_in_day(
            self.now_min,
            self.plan_yesterday.schedule,
            self.rec_yesterday
                .as_ref()
                .is_some_and(|r| r.in_at.is_some()),
            self.plan_today.schedule,
        );
        ("in", day)
    }
}

async fn today(State(state): State<AppState>, emp: EmployeeUser) -> ApiResult<Json<Value>> {
    let s = situation(&state, emp.employee_id).await?;
    let (action, day) = s.next_action();
    let (work_date, plan, rec) = match day {
        DayChoice::Today => (s.today, &s.plan_today, &s.rec_today),
        DayChoice::Yesterday => (
            s.today - Duration::days(1),
            &s.plan_yesterday,
            &s.rec_yesterday,
        ),
    };
    let leave = approved_leave(&state.db, work_date, work_date).await?;
    let v = view(
        work_date,
        plan,
        rec.as_ref(),
        leave_on(&leave, emp.employee_id, work_date),
        s.now,
        &s.biz.timezone,
    );
    let location = my_location(&state.db, emp.employee_id).await?;
    Ok(Json(json!({
        "server_time": fmt_ts(s.now),
        "timezone": s.biz.timezone,
        "work_date": fmt_date(work_date),
        "plan": plan,
        "record": rec,
        "status": v.status,
        "next_action": action,
        "location": location,
        "rules": {
            "require_selfie": s.biz.require_selfie,
            "validate_location": s.biz.validate_location,
            "gps_accuracy_m": s.biz.gps_accuracy_m,
            "grace_minutes": s.biz.grace_minutes,
            "photo_retention_days": s.biz.photo_retention_days,
        },
        "yesterday_missing_out": s.rec_yesterday.as_ref().is_some_and(|r| r.in_at.is_some() && r.out_at.is_none()) && !open_overnight(&s.rec_yesterday),
    })))
}

fn num(form: &files::Form, key: &str) -> Option<f64> {
    form.text(key)
        .and_then(|v| v.trim().parse::<f64>().ok())
        .filter(|v| v.is_finite())
}

async fn clock(
    State(state): State<AppState>,
    emp: EmployeeUser,
    mp: Multipart,
) -> ApiResult<Json<Value>> {
    let form = files::read_form(mp, files::MAX_PHOTO).await?;
    let action = form.text("action").unwrap_or_default().to_string();
    let s = situation(&state, emp.employee_id).await?;
    let (next, day) = s.next_action();
    match (action.as_str(), next) {
        ("in", "in") | ("out", "out") => {}
        ("in", _) => return Err(ApiError::conflict("attendance.already_clocked_in")),
        ("out", "done") => return Err(ApiError::conflict("attendance.already_clocked_out")),
        ("out", _) => return Err(ApiError::conflict("attendance.not_clocked_in")),
        _ => return Err(ApiError::invalid("action")),
    }

    // Selfie: live camera only (enforced in the UI), re-encoded here to drop EXIF.
    let photo = match form.file.as_ref() {
        Some(f) if f.kind.is_image() => {
            let bytes = f.bytes.clone();
            let jpeg = tokio::task::spawn_blocking(move || files::reencode_jpeg(&bytes, 720, 80))
                .await
                .map_err(|_| ApiError::internal())??;
            let month = &fmt_date(s.today)[..7];
            Some(files::store(&state.photos_dir(), month, "jpg", &jpeg).await?)
        }
        Some(_) => return Err(ApiError::validation("file", "upload.bad_type")),
        None if s.biz.require_selfie => {
            return Err(ApiError::validation("file", "attendance.selfie_required"));
        }
        None => None,
    };

    let loc = my_location(&state.db, emp.employee_id).await?;
    let fix = Fix {
        lat: num(&form, "lat").filter(|v| (-90.0..=90.0).contains(v)),
        lng: num(&form, "lng").filter(|v| (-180.0..=180.0).contains(v)),
        accuracy_m: num(&form, "accuracy").filter(|v| *v >= 0.0),
        mock: matches!(form.text("mock"), Some("1" | "true")),
    };
    let place = Place {
        lat: loc.lat,
        lng: loc.lng,
        radius_m: loc.radius_m as f64,
    };
    let (flags, distance) = rules::position_flags(
        &fix,
        &place,
        s.biz.gps_accuracy_m as f64,
        s.biz.validate_location,
    );
    let flags_s = flags.join(",");

    let (work_date, plan) = match day {
        DayChoice::Today => (s.today, &s.plan_today),
        DayChoice::Yesterday => (s.today - Duration::days(1), &s.plan_yesterday),
    };
    let rel = s.now_min + if day == DayChoice::Yesterday { DAY } else { 0 };
    let now_s = fmt_ts(s.now);
    let mut tx = state.db.begin().await?;
    // A double tap sends two requests that both pass `next_action`; the WHERE guards
    // let only the first one write, so the second cannot overwrite its time or photo.
    let id: Option<i64> = if action == "in" {
        let late = plan.schedule.map_or(0, |sc| {
            rules::late_minutes(sc, rel, s.biz.grace_minutes as i32)
        });
        sqlx::query_scalar(
            "INSERT INTO attendance (employee_id, work_date, shift_id, sched_start_min, sched_end_min, in_at, in_photo,
                in_lat, in_lng, in_accuracy_m, in_distance_m, in_flags, late_minutes, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
             ON CONFLICT (employee_id, work_date) DO UPDATE SET
                shift_id = excluded.shift_id, sched_start_min = excluded.sched_start_min, sched_end_min = excluded.sched_end_min,
                in_at = excluded.in_at, in_photo = excluded.in_photo, in_lat = excluded.in_lat, in_lng = excluded.in_lng,
                in_accuracy_m = excluded.in_accuracy_m, in_distance_m = excluded.in_distance_m, in_flags = excluded.in_flags,
                late_minutes = excluded.late_minutes, unexcused = 0, updated_at = excluded.updated_at
             WHERE attendance.in_at IS NULL
             RETURNING id",
        )
        .bind(emp.employee_id)
        .bind(fmt_date(work_date))
        .bind(plan.shift_id)
        .bind(plan.schedule.map(|x| x.start_min))
        .bind(plan.schedule.map(|x| x.end_min))
        .bind(&now_s)
        .bind(&photo)
        .bind(fix.lat)
        .bind(fix.lng)
        .bind(fix.accuracy_m)
        .bind(distance)
        .bind(&flags_s)
        .bind(late)
        .bind(&now_s)
        .bind(&now_s)
        .fetch_optional(&mut *tx)
        .await?
    } else {
        let rec = match day {
            DayChoice::Today => s.rec_today.as_ref(),
            DayChoice::Yesterday => s.rec_yesterday.as_ref(),
        }
        .ok_or_else(ApiError::internal)?;
        let sched = match (rec.sched_start_min, rec.sched_end_min) {
            (Some(a), Some(b)) => Some(Schedule {
                start_min: a as i32,
                end_min: b as i32,
            }),
            _ => None,
        };
        let early = sched.map_or(0, |sc| rules::early_minutes(sc, rel));
        let r = sqlx::query(
            "UPDATE attendance SET out_at = ?, out_photo = ?, out_lat = ?, out_lng = ?, out_accuracy_m = ?,
                out_distance_m = ?, out_flags = ?, early_minutes = ?, updated_at = ? WHERE id = ? AND out_at IS NULL",
        )
        .bind(&now_s)
        .bind(&photo)
        .bind(fix.lat)
        .bind(fix.lng)
        .bind(fix.accuracy_m)
        .bind(distance)
        .bind(&flags_s)
        .bind(early)
        .bind(&now_s)
        .bind(rec.id)
        .execute(&mut *tx)
        .await?;
        (r.rows_affected() == 1).then_some(rec.id)
    };
    let Some(id) = id else {
        files::remove(&state.photos_dir(), photo.as_deref()).await;
        return Err(ApiError::conflict(if action == "in" {
            "attendance.already_clocked_in"
        } else {
            "attendance.already_clocked_out"
        }));
    };
    if !flags.is_empty() {
        activity::notify_admins(
            &mut tx,
            s.now,
            Some(emp.user.id),
            "attendance_flagged",
            json!({ "name": emp.user.name, "flags": flags, "action": action }),
            Some(&format!("/attendance?date={}", fmt_date(work_date))),
        )
        .await?;
    }
    tx.commit().await?;
    let rec = record_by_id(&state.db, id).await?;
    Ok(Json(
        json!({ "record": rec, "flags": flags, "distance_m": distance }),
    ))
}

#[derive(Deserialize)]
struct NoteBody {
    record_id: i64,
    action: String,
    note: String,
}

/// The employee explains a clock-in/out (shown to admins on the record).
async fn clock_note(
    State(state): State<AppState>,
    emp: EmployeeUser,
    JsonBody(b): JsonBody<NoteBody>,
) -> ApiResult<Json<Record>> {
    let note = required_text(&b.note, "note", 300)?;
    let rec = record_by_id(&state.db, b.record_id).await?;
    if rec.employee_id != emp.employee_id {
        return Err(ApiError::not_found());
    }
    let sql = match b.action.as_str() {
        "in" if rec.in_at.is_some() => "UPDATE attendance SET in_note = ? WHERE id = ?",
        "out" if rec.out_at.is_some() => "UPDATE attendance SET out_note = ? WHERE id = ?",
        "in" | "out" => return Err(ApiError::conflict("attendance.not_clocked_in")),
        _ => return Err(ApiError::invalid("action")),
    };
    sqlx::query(sql)
        .bind(note)
        .bind(rec.id)
        .execute(&state.db)
        .await?;
    Ok(Json(record_by_id(&state.db, rec.id).await?))
}

async fn record_by_id(db: &SqlitePool, id: i64) -> ApiResult<Record> {
    let sql = format!("{RECORD_SELECT} WHERE id = ?");
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(db)
        .await?
        .ok_or_else(ApiError::not_found)
}

// ---- Month history (employee and admin) ------------------------------------

#[derive(Deserialize)]
struct MonthQuery {
    month: Option<String>,
    location_id: Option<i64>,
}

fn parse_month(m: Option<&str>, today: Date) -> ApiResult<(i32, u8, Date, Date)> {
    let (y, mo) = match m {
        Some(s) => {
            let (y, mo) = s.split_once('-').ok_or(ApiError::invalid("month"))?;
            (
                y.parse::<i32>().map_err(|_| ApiError::invalid("month"))?,
                mo.parse::<u8>().map_err(|_| ApiError::invalid("month"))?,
            )
        }
        None => (today.year(), today.month() as u8),
    };
    let (s, e) = month_bounds(y, mo).ok_or(ApiError::invalid("month"))?;
    Ok((y, mo, s, e))
}

#[derive(Serialize, Default, Clone)]
pub struct Counts {
    pub present: i64,
    pub late: i64,
    pub absent: i64,
    pub alfa: i64,
    pub leave: i64,
    pub permit: i64,
    pub sick: i64,
    pub off: i64,
    pub missing_out: i64,
    pub late_minutes: i64,
    pub scheduled: i64,
    /// Approved overtime that starts in the period.
    pub overtime_minutes: i64,
}

impl Counts {
    fn add(&mut self, v: &DayView, rec: Option<&Record>, scheduled: bool) {
        match v.status {
            DayStatus::Present => self.present += 1,
            DayStatus::Late => self.late += 1,
            DayStatus::Absent => self.absent += 1,
            DayStatus::Alfa => self.alfa += 1,
            DayStatus::Leave => self.leave += 1,
            DayStatus::Permit => self.permit += 1,
            DayStatus::Sick => self.sick += 1,
            DayStatus::Off => self.off += 1,
            DayStatus::NotYet | DayStatus::Upcoming => {}
        }
        if v.missing_out {
            self.missing_out += 1;
        }
        if scheduled && !matches!(v.status, DayStatus::Upcoming) {
            self.scheduled += 1;
        }
        self.late_minutes += rec.map_or(0, |r| r.late_minutes);
    }
}

async fn month_view(state: &AppState, employee_id: i64, month: Option<&str>) -> ApiResult<Value> {
    let biz = business(&state.db).await?;
    let now = state.clock.now();
    let today = local_date(now, &biz.timezone);
    let (y, m, start, end) = parse_month(month, today)?;
    let planner = Planner::load(&state.db, start, end).await?;
    let recs = records_between(&state.db, start, end, Some(employee_id)).await?;
    let leave = approved_leave(&state.db, start, end).await?;
    let join: String = sqlx::query_scalar("SELECT join_date FROM employees WHERE id = ?")
        .bind(employee_id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(ApiError::not_found)?;
    let join = parse_date(&join)
        .unwrap_or(start)
        .max(biz.since().unwrap_or(start));
    let mut counts = Counts::default();
    let mut days = Vec::new();
    let mut d = end;
    // Newest first, as in the history list.
    while d >= start {
        if d >= join {
            let plan = planner.day(employee_id, d);
            let rec = recs.get(&(employee_id, d));
            let v = view(
                d,
                &plan,
                rec,
                leave_on(&leave, employee_id, d),
                now,
                &biz.timezone,
            );
            counts.add(&v, rec, plan.schedule.is_some());
            if d <= today {
                days.push(json!({
                    "date": fmt_date(d), "plan": plan, "record": rec, "status": v.status,
                    "missing_out": v.missing_out, "flagged": v.flagged,
                }));
            }
        }
        d -= Duration::days(1);
    }
    Ok(json!({ "year": y, "month": m, "counts": counts, "days": days }))
}

async fn my_month(
    State(state): State<AppState>,
    emp: EmployeeUser,
    Query(q): Query<MonthQuery>,
) -> ApiResult<Json<Value>> {
    Ok(Json(
        month_view(&state, emp.employee_id, q.month.as_deref()).await?,
    ))
}

async fn employee_month(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<i64>,
    Query(q): Query<MonthQuery>,
) -> ApiResult<Json<Value>> {
    can_view(&user, id)?;
    Ok(Json(month_view(&state, id, q.month.as_deref()).await?))
}

// ---- Admin: daily and monthly recap -----------------------------------------

#[derive(sqlx::FromRow)]
pub struct EmpLite {
    pub id: i64,
    pub name: String,
    pub position: String,
    pub location_id: i64,
    pub location_name: String,
    pub has_photo: bool,
    pub join_date: String,
}

async fn active_employees(db: &SqlitePool, location_id: Option<i64>) -> ApiResult<Vec<EmpLite>> {
    Ok(sqlx::query_as(
        "SELECT e.id, u.name, e.position, e.location_id, l.name AS location_name, e.photo_path IS NOT NULL AS has_photo, e.join_date
         FROM employees e JOIN users u ON u.id = e.user_id JOIN locations l ON l.id = e.location_id
         WHERE e.active = 1 AND (?1 IS NULL OR e.location_id = ?1) ORDER BY u.name COLLATE NOCASE",
    )
    .bind(location_id)
    .fetch_all(db)
    .await?)
}

#[derive(Deserialize)]
struct DailyQuery {
    date: Option<String>,
    location_id: Option<i64>,
}

async fn daily(
    State(state): State<AppState>,
    AdminUser(_): AdminUser,
    Query(q): Query<DailyQuery>,
) -> ApiResult<Json<Value>> {
    let biz = business(&state.db).await?;
    let now = state.clock.now();
    let today = local_date(now, &biz.timezone);
    let date = match q.date.as_deref() {
        Some(s) => parse_date(s).ok_or(ApiError::invalid("date"))?,
        None => today,
    };
    let prev = date - Duration::days(1);
    let planner = Planner::load(&state.db, prev, date).await?;
    let recs = records_between(&state.db, prev, date, None).await?;
    let leave = approved_leave(&state.db, prev, date).await?;
    let emps = active_employees(&state.db, q.location_id).await?;
    let mut rows = Vec::new();
    let (mut total, mut clocked_in, mut late, mut not_in, mut missing_prev, mut flagged) =
        (0, 0, 0, 0, 0, 0);
    for e in &emps {
        if parse_date(&e.join_date).is_some_and(|j| j > date) {
            continue;
        }
        let plan = planner.day(e.id, date);
        let rec = recs.get(&(e.id, date));
        let v = view(
            date,
            &plan,
            rec,
            leave_on(&leave, e.id, date),
            now,
            &biz.timezone,
        );
        // Yesterday's open record (e.g. forgot to clock out, or night shift still running).
        let prev_plan = planner.day(e.id, prev);
        let prev_rec = recs.get(&(e.id, prev));
        let prev_v = view(prev, &prev_plan, prev_rec, None, now, &biz.timezone);
        if plan.schedule.is_some() || rec.is_some_and(|r| r.in_at.is_some()) {
            total += 1;
        }
        if rec.is_some_and(|r| r.in_at.is_some()) {
            clocked_in += 1;
        }
        if v.status == DayStatus::Late {
            late += 1;
        }
        if matches!(v.status, DayStatus::Absent | DayStatus::NotYet) {
            not_in += 1;
        }
        if prev_v.missing_out {
            missing_prev += 1;
        }
        if v.flagged {
            flagged += 1;
        }
        let attention = v.flagged
            || v.missing_out
            || prev_v.missing_out
            || matches!(
                v.status,
                DayStatus::Late | DayStatus::Absent | DayStatus::NotYet | DayStatus::Alfa
            );
        rows.push(json!({
            "employee_id": e.id, "name": e.name, "position": e.position, "has_photo": e.has_photo,
            "location_id": e.location_id, "location_name": e.location_name,
            "plan": plan, "record": rec, "status": v.status, "missing_out": v.missing_out,
            "flagged": v.flagged, "attention": attention,
            "previous": prev_rec.filter(|_| prev_v.missing_out).map(|r| json!({ "record": r, "plan": prev_plan })),
        }));
    }
    Ok(Json(json!({
        "date": fmt_date(date),
        "today": fmt_date(today),
        "summary": {
            "total": total, "clocked_in": clocked_in, "late": late, "not_in": not_in,
            "missing_out_yesterday": missing_prev, "flagged": flagged,
        },
        "rows": rows,
    })))
}

/// Approved overtime minutes per employee for requests starting between `start` and `end`.
pub async fn overtime_minutes(
    db: &SqlitePool,
    start: Date,
    end: Date,
) -> ApiResult<HashMap<i64, i64>> {
    let rows: Vec<(i64, i64)> = sqlx::query_as(
        "SELECT employee_id, sum(((end_min - start_min) % 1440 + 1440) % 1440) FROM requests
         WHERE kind = 'overtime' AND status = 'approved' AND start_date BETWEEN ? AND ? GROUP BY employee_id",
    )
    .bind(fmt_date(start))
    .bind(fmt_date(end))
    .fetch_all(db)
    .await?;
    Ok(rows.into_iter().collect())
}

pub async fn monthly_rows(
    state: &AppState,
    month: Option<&str>,
    location_id: Option<i64>,
) -> ApiResult<(i32, u8, Vec<(EmpLite, Counts)>)> {
    let biz = business(&state.db).await?;
    let now = state.clock.now();
    let today = local_date(now, &biz.timezone);
    let (y, m, start, end) = parse_month(month, today)?;
    let planner = Planner::load(&state.db, start, end).await?;
    let recs = records_between(&state.db, start, end, None).await?;
    let leave = approved_leave(&state.db, start, end).await?;
    let overtime = overtime_minutes(&state.db, start, end).await?;
    let mut out = Vec::new();
    for e in active_employees(&state.db, location_id).await? {
        let join = parse_date(&e.join_date)
            .unwrap_or(start)
            .max(biz.since().unwrap_or(start));
        let mut c = Counts {
            overtime_minutes: overtime.get(&e.id).copied().unwrap_or(0),
            ..Default::default()
        };
        let mut d = start.max(join);
        while d <= end.min(today) {
            let plan = planner.day(e.id, d);
            let rec = recs.get(&(e.id, d));
            let v = view(d, &plan, rec, leave_on(&leave, e.id, d), now, &biz.timezone);
            c.add(&v, rec, plan.schedule.is_some());
            d += Duration::days(1);
        }
        out.push((e, c));
    }
    Ok((y, m, out))
}

async fn monthly(
    State(state): State<AppState>,
    AdminUser(_): AdminUser,
    Query(q): Query<MonthQuery>,
) -> ApiResult<Json<Value>> {
    let (y, m, rows) = monthly_rows(&state, q.month.as_deref(), q.location_id).await?;
    let rows: Vec<Value> = rows
        .into_iter()
        .map(|(e, c)| json!({ "employee_id": e.id, "name": e.name, "position": e.position, "has_photo": e.has_photo, "location_name": e.location_name, "counts": c }))
        .collect();
    Ok(Json(json!({ "year": y, "month": m, "rows": rows })))
}

#[derive(Deserialize)]
struct ExportQuery {
    month: Option<String>,
    location_id: Option<i64>,
    lang: Option<String>,
}

async fn export(
    State(state): State<AppState>,
    AdminUser(_): AdminUser,
    Query(q): Query<ExportQuery>,
) -> ApiResult<Response> {
    let (y, m, rows) = monthly_rows(&state, q.month.as_deref(), q.location_id).await?;
    let en = q.lang.as_deref() == Some("en");
    let headers: [&str; 13] = if en {
        [
            "Name",
            "Position",
            "Location",
            "Work days",
            "Present",
            "Late",
            "Late (min)",
            "Absent",
            "Alfa",
            "Leave",
            "Permit",
            "Sick",
            "Overtime (min)",
        ]
    } else {
        [
            "Nama",
            "Jabatan",
            "Lokasi",
            "Hari kerja",
            "Hadir",
            "Terlambat",
            "Telat (menit)",
            "Tidak hadir",
            "Alfa",
            "Cuti",
            "Izin",
            "Sakit",
            "Lembur (menit)",
        ]
    };
    let data: Vec<Vec<crate::xlsx::Cell>> = rows
        .iter()
        .map(|(e, c)| {
            use crate::xlsx::Cell::{N, T};
            vec![
                T(e.name.clone()),
                T(e.position.clone()),
                T(e.location_name.clone()),
                N(c.scheduled),
                N(c.present + c.late),
                N(c.late),
                N(c.late_minutes),
                N(c.absent),
                N(c.alfa),
                N(c.leave),
                N(c.permit),
                N(c.sick),
                N(c.overtime_minutes),
            ]
        })
        .collect();
    let sheet = if en { "Attendance" } else { "Kehadiran" };
    let bytes = crate::xlsx::build(sheet, &headers, &data)?;
    let name = format!(
        "{}-{y}-{m:02}.xlsx",
        if en { "attendance" } else { "kehadiran" }
    );
    Ok(crate::xlsx::response(bytes, &name))
}

// ---- Detail, photos ---------------------------------------------------------

#[derive(Serialize, sqlx::FromRow)]
struct CorrectionRow {
    id: i64,
    by_name: Option<String>,
    reason: String,
    before: String,
    after: String,
    at: String,
}

async fn record_detail(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let rec = record_by_id(&state.db, id).await?;
    can_view(&user, rec.employee_id)?;
    let biz = business(&state.db).await?;
    let date = parse_date(&rec.work_date).ok_or_else(ApiError::internal)?;
    let planner = Planner::load(&state.db, date, date).await?;
    let plan = planner.day(rec.employee_id, date);
    let leave = approved_leave(&state.db, date, date).await?;
    let v = view(
        date,
        &plan,
        Some(&rec),
        leave_on(&leave, rec.employee_id, date),
        state.clock.now(),
        &biz.timezone,
    );
    let corrections: Vec<CorrectionRow> = sqlx::query_as(
        "SELECT c.id, u.name AS by_name, c.reason, c.before, c.after, c.at FROM attendance_corrections c
         LEFT JOIN users u ON u.id = c.by_user WHERE c.attendance_id = ? ORDER BY c.at DESC",
    )
    .bind(id)
    .fetch_all(&state.db)
    .await?;
    let emp: (String, String, String, Option<f64>, Option<f64>, i64) = sqlx::query_as(
        "SELECT u.name, e.position, l.name, l.lat, l.lng, l.radius_m FROM employees e JOIN users u ON u.id = e.user_id
         JOIN locations l ON l.id = e.location_id WHERE e.id = ?",
    )
    .bind(rec.employee_id)
    .fetch_one(&state.db)
    .await?;
    Ok(Json(json!({
        "record": rec, "plan": plan, "status": v.status, "missing_out": v.missing_out,
        "employee": { "name": emp.0, "position": emp.1 },
        "location": { "name": emp.2, "lat": emp.3, "lng": emp.4, "radius_m": emp.5 },
        "corrections": corrections,
    })))
}

async fn record_photo(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, side)): Path<(i64, String)>,
) -> ApiResult<Response> {
    let col = match side.as_str() {
        "in" => "in_photo",
        "out" => "out_photo",
        _ => return Err(ApiError::not_found()),
    };
    let row: Option<(i64, Option<String>)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT employee_id, {col} FROM attendance WHERE id = ?"
    )))
    .bind(id)
    .fetch_optional(&state.db)
    .await?;
    let (emp, path) = row.ok_or_else(ApiError::not_found)?;
    can_view(&user, emp)?;
    let path = path.ok_or(ApiError::new(
        axum::http::StatusCode::NOT_FOUND,
        "attendance.photo_deleted",
    ))?;
    files::serve(&state.photos_dir(), &path, None).await
}

// ---- Corrections and Alfa ---------------------------------------------------

#[derive(Deserialize)]
struct CorrectBody {
    employee_id: i64,
    work_date: String,
    /// `HH:MM`, empty/null to clear
    in_time: Option<String>,
    out_time: Option<String>,
    reason: String,
}

fn snapshot(r: Option<&Record>) -> Value {
    json!({
        "in_at": r.and_then(|r| r.in_at.clone()),
        "out_at": r.and_then(|r| r.out_at.clone()),
        "late_minutes": r.map_or(0, |r| r.late_minutes),
        "early_minutes": r.map_or(0, |r| r.early_minutes),
        "unexcused": r.is_some_and(|r| r.unexcused),
    })
}

/// The recorded clock-in / clock-out of one day, in local minutes.
pub async fn recorded_minutes(
    db: &SqlitePool,
    tz: &str,
    employee_id: i64,
    date: Date,
) -> ApiResult<(Option<i32>, Option<i32>)> {
    let row: Option<(Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT in_at, out_at FROM attendance WHERE employee_id = ? AND work_date = ?",
    )
    .bind(employee_id)
    .bind(fmt_date(date))
    .fetch_optional(db)
    .await?;
    let minutes = |ts: Option<String>| {
        ts.as_deref()
            .and_then(parse_ts)
            .map(|t| local_minutes(t, tz))
    };
    Ok(row.map_or((None, None), |(i, o)| (minutes(i), minutes(o))))
}

/// A correction ready to be written: computed outside the transaction.
pub struct Correction {
    employee_id: i64,
    user_id: i64,
    date: Date,
    plan: Planned,
    before: Option<Record>,
    in_at: Option<String>,
    out_at: Option<String>,
    late: i32,
    early: i32,
}

/// Work out a correction of one day to `in_min` / `out_min` (local minutes).
/// A side whose minute equals the recorded one keeps its exact timestamp.
pub async fn prepare_correction(
    db: &SqlitePool,
    biz: &Business,
    employee_id: i64,
    date: Date,
    in_min: Option<i32>,
    out_min: Option<i32>,
) -> ApiResult<Correction> {
    if out_min.is_some() && in_min.is_none() {
        return Err(ApiError::validation("in_time", "attendance.out_without_in"));
    }
    let user_id: i64 = sqlx::query_scalar("SELECT user_id FROM employees WHERE id = ?")
        .bind(employee_id)
        .fetch_optional(db)
        .await?
        .ok_or(ApiError::invalid("employee_id"))?;
    let planner = Planner::load(db, date, date).await?;
    let plan = planner.day(employee_id, date);
    let mut recs = records_between(db, date, date, Some(employee_id)).await?;
    let before = recs.remove(&(employee_id, date));
    let tz = &biz.timezone;
    let recorded = |ts: &Option<String>| {
        ts.as_deref()
            .and_then(parse_ts)
            .map(|t| (local_minutes(t, tz), ts.clone()))
    };
    let (rec_in, rec_out) = before
        .as_ref()
        .map_or((None, None), |r| (recorded(&r.in_at), recorded(&r.out_at)));
    // Out before in means the next day (overnight).
    let out_rel = match (in_min, out_min) {
        (Some(i), Some(o)) if o <= i => Some(o + DAY),
        (_, o) => o,
    };
    let in_at = match (in_min, rec_in) {
        (Some(m), Some((r, ts))) if m == r => ts,
        (m, _) => m.map(|m| fmt_ts(at_local(date, m, tz))),
    };
    let out_at = match (out_min, rec_out) {
        (Some(m), Some((r, ts))) if m == r => ts,
        _ => out_rel.map(|m| fmt_ts(at_local(date, m, tz))),
    };
    let late = match (plan.schedule, in_min) {
        (Some(s), Some(i)) => rules::late_minutes(s, i, biz.grace_minutes as i32),
        _ => 0,
    };
    let early = match (plan.schedule, out_rel) {
        (Some(s), Some(o)) => rules::early_minutes(s, o),
        _ => 0,
    };
    Ok(Correction {
        employee_id,
        user_id,
        date,
        plan,
        before,
        in_at,
        out_at,
        late,
        early,
    })
}

/// Write a prepared correction with its history row, activity log and notification.
pub async fn write_correction(
    tx: &mut SqliteConnection,
    c: &Correction,
    by_user: i64,
    reason: &str,
    now: OffsetDateTime,
) -> ApiResult<i64> {
    let now_s = fmt_ts(now);
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO attendance (employee_id, work_date, shift_id, sched_start_min, sched_end_min, in_at, out_at,
            late_minutes, early_minutes, corrected, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, 1, ?, ?)
         ON CONFLICT (employee_id, work_date) DO UPDATE SET
            shift_id = excluded.shift_id, sched_start_min = excluded.sched_start_min, sched_end_min = excluded.sched_end_min,
            in_at = excluded.in_at, out_at = excluded.out_at, late_minutes = excluded.late_minutes,
            early_minutes = excluded.early_minutes, unexcused = 0, corrected = 1, updated_at = excluded.updated_at
         RETURNING id",
    )
    .bind(c.employee_id)
    .bind(fmt_date(c.date))
    .bind(c.plan.shift_id)
    .bind(c.plan.schedule.map(|s| s.start_min))
    .bind(c.plan.schedule.map(|s| s.end_min))
    .bind(&c.in_at)
    .bind(&c.out_at)
    .bind(c.late)
    .bind(c.early)
    .bind(&now_s)
    .bind(&now_s)
    .fetch_one(&mut *tx)
    .await?;
    let before = snapshot(c.before.as_ref());
    let after = json!({ "in_at": c.in_at, "out_at": c.out_at, "late_minutes": c.late, "early_minutes": c.early, "unexcused": false });
    sqlx::query("INSERT INTO attendance_corrections (attendance_id, by_user, reason, before, after, at) VALUES (?, ?, ?, ?, ?, ?)")
        .bind(id)
        .bind(by_user)
        .bind(reason)
        .bind(before.to_string())
        .bind(after.to_string())
        .bind(&now_s)
        .execute(&mut *tx)
        .await?;
    activity::log(&mut *tx, now, Some(by_user), "attendance.corrected", Some(("employee", c.employee_id)),
        json!({ "work_date": fmt_date(c.date), "reason": reason, "before": before, "after": after })).await?;
    activity::notify(
        &mut *tx,
        now,
        c.user_id,
        "attendance_corrected",
        json!({ "date": fmt_date(c.date) }),
        Some("/me/attendance"),
    )
    .await?;
    Ok(id)
}

async fn correct(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    JsonBody(b): JsonBody<CorrectBody>,
) -> ApiResult<Json<Value>> {
    let reason = required_text(&b.reason, "reason", 300)?;
    let date = parse_date(&b.work_date).ok_or(ApiError::invalid("work_date"))?;
    let biz = business(&state.db).await?;
    let now = state.clock.now();
    if date > local_date(now, &biz.timezone) {
        return Err(ApiError::validation("work_date", "attendance.future_date"));
    }
    let parse = |v: &Option<String>, field: &'static str| -> ApiResult<Option<i32>> {
        match v.as_deref().map(str::trim) {
            None | Some("") => Ok(None),
            Some(s) => parse_hm(s).map(Some).ok_or(ApiError::invalid(field)),
        }
    };
    let in_min = parse(&b.in_time, "in_time")?;
    let out_min = parse(&b.out_time, "out_time")?;
    let c = prepare_correction(&state.db, &biz, b.employee_id, date, in_min, out_min).await?;
    let mut tx = state.db.begin().await?;
    let id = write_correction(&mut tx, &c, admin.id, &reason, now).await?;
    tx.commit().await?;
    Ok(Json(json!({ "id": id })))
}

#[derive(Deserialize)]
struct AlfaBody {
    employee_id: i64,
    work_date: String,
    reason: Option<String>,
    /// false removes the mark
    unexcused: Option<bool>,
}

async fn alfa(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    JsonBody(b): JsonBody<AlfaBody>,
) -> ApiResult<Json<Value>> {
    let date = parse_date(&b.work_date).ok_or(ApiError::invalid("work_date"))?;
    let mark = b.unexcused.unwrap_or(true);
    let reason =
        crate::extract::optional_text(b.reason.as_deref(), "reason", 300)?.unwrap_or_default();
    let biz = business(&state.db).await?;
    let now = state.clock.now();
    if date > local_date(now, &biz.timezone) {
        return Err(ApiError::validation("work_date", "attendance.future_date"));
    }
    let user_id: i64 = sqlx::query_scalar("SELECT user_id FROM employees WHERE id = ?")
        .bind(b.employee_id)
        .fetch_optional(&state.db)
        .await?
        .ok_or(ApiError::invalid("employee_id"))?;
    let recs = records_between(&state.db, date, date, Some(b.employee_id)).await?;
    let before = recs.get(&(b.employee_id, date));
    if mark && before.is_some_and(|r| r.in_at.is_some()) {
        return Err(ApiError::conflict("attendance.has_clock_in"));
    }
    let planner = Planner::load(&state.db, date, date).await?;
    let plan = planner.day(b.employee_id, date);
    // Days off and observed holidays have nothing to be absent from.
    if mark && plan.schedule.is_none() {
        return Err(ApiError::conflict("attendance.not_scheduled"));
    }
    let now_s = fmt_ts(now);
    let mut tx = state.db.begin().await?;
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO attendance (employee_id, work_date, shift_id, sched_start_min, sched_end_min, unexcused, corrected, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, 1, ?, ?)
         ON CONFLICT (employee_id, work_date) DO UPDATE SET unexcused = excluded.unexcused, corrected = 1, updated_at = excluded.updated_at
         RETURNING id",
    )
    .bind(b.employee_id)
    .bind(fmt_date(date))
    .bind(plan.shift_id)
    .bind(plan.schedule.map(|s| s.start_min))
    .bind(plan.schedule.map(|s| s.end_min))
    .bind(mark)
    .bind(&now_s)
    .bind(&now_s)
    .fetch_one(&mut *tx)
    .await?;
    let mut after = snapshot(before);
    after["unexcused"] = json!(mark);
    sqlx::query("INSERT INTO attendance_corrections (attendance_id, by_user, reason, before, after, at) VALUES (?, ?, ?, ?, ?, ?)")
        .bind(id)
        .bind(admin.id)
        .bind(&reason)
        .bind(snapshot(before).to_string())
        .bind(after.to_string())
        .bind(&now_s)
        .execute(&mut *tx)
        .await?;
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        if mark {
            "attendance.alfa"
        } else {
            "attendance.alfa_removed"
        },
        Some(("employee", b.employee_id)),
        json!({ "work_date": fmt_date(date), "reason": reason }),
    )
    .await?;
    if mark {
        activity::notify(
            &mut tx,
            now,
            user_id,
            "attendance_alfa",
            json!({ "date": fmt_date(date) }),
            Some("/me/attendance"),
        )
        .await?;
    }
    tx.commit().await?;
    Ok(Json(json!({ "id": id })))
}

/// Delete selfies older than the retention setting. Returns how many files were removed.
pub async fn purge_photos(state: &AppState) -> ApiResult<u64> {
    let biz = match business(&state.db).await {
        Ok(b) => b,
        Err(_) => return Ok(0),
    };
    if biz.photo_retention_days <= 0 {
        return Ok(0);
    }
    let cutoff = fmt_date(
        local_date(state.clock.now(), &biz.timezone) - Duration::days(biz.photo_retention_days),
    );
    let rows: Vec<(i64, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT id, in_photo, out_photo FROM attendance WHERE work_date < ? AND (in_photo IS NOT NULL OR out_photo IS NOT NULL)",
    )
    .bind(&cutoff)
    .fetch_all(&state.db)
    .await?;
    let mut n = 0;
    for (id, a, b) in rows {
        for p in [a, b].into_iter().flatten() {
            files::remove(&state.photos_dir(), Some(&p)).await;
            n += 1;
        }
        sqlx::query("UPDATE attendance SET in_photo = NULL, out_photo = NULL WHERE id = ?")
            .bind(id)
            .execute(&state.db)
            .await?;
    }
    Ok(n)
}

/// Remove every stored selfie now (Settings > delete photos).
pub async fn purge_all_photos(state: &AppState) -> ApiResult<u64> {
    let rows: Vec<(i64, Option<String>, Option<String>)> =
        sqlx::query_as("SELECT id, in_photo, out_photo FROM attendance WHERE in_photo IS NOT NULL OR out_photo IS NOT NULL")
            .fetch_all(&state.db)
            .await?;
    let mut n = 0;
    for (id, a, b) in rows {
        for p in [a, b].into_iter().flatten() {
            files::remove(&state.photos_dir(), Some(&p)).await;
            n += 1;
        }
        sqlx::query("UPDATE attendance SET in_photo = NULL, out_photo = NULL WHERE id = ?")
            .bind(id)
            .execute(&state.db)
            .await?;
    }
    Ok(n)
}
