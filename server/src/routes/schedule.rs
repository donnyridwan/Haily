//! Shifts and the weekly schedule, plus the `Planner` that answers
//! "what is employee X scheduled to work on day D?".

use std::collections::HashMap;

use axum::extract::{Path, Query, State};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use time::{Date, Duration};

use crate::AppState;
use crate::activity;
use crate::auth::{AdminUser, CurrentUser, EmployeeUser};
use crate::error::{ApiError, ApiResult};
use crate::extract::{JsonBody, required_text};
use crate::routes::{business, ok};
use crate::rules::attendance::Schedule;
use crate::timeutil::{fmt_date, local_date, parse_date, week_start, weekday_num};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/shifts", get(list_shifts).post(create_shift))
        .route("/shifts/{id}", patch(update_shift).delete(delete_shift))
        .route("/schedule", get(get_schedule).put(put_schedule))
        .route("/schedule/copy", post(copy_week))
        .route("/me/schedule", get(my_schedule))
}

// ---- Planner ----------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct Planned {
    /// `default` (business work hours), `shift` or `off`.
    pub kind: &'static str,
    pub shift_id: Option<i64>,
    pub shift_name: Option<String>,
    pub schedule: Option<Schedule>,
    /// Name of the observed holiday when the day is off for that reason.
    pub holiday: Option<String>,
}

#[derive(Clone, sqlx::FromRow, Serialize)]
pub struct Shift {
    pub id: i64,
    pub name: String,
    pub start_min: i64,
    pub end_min: i64,
    pub active: bool,
}

pub struct Planner {
    hours: HashMap<i64, Option<Schedule>>,
    shifts: HashMap<i64, Shift>,
    assigned: HashMap<(i64, Date), Option<i64>>,
    /// Observed holidays by date: `(location_id or None for everyone, name)`.
    holidays: HashMap<Date, Vec<(Option<i64>, String)>>,
    locations: HashMap<i64, i64>,
}

impl Planner {
    /// Load everything needed for days `start..=end`.
    pub async fn load(db: &SqlitePool, start: Date, end: Date) -> ApiResult<Self> {
        let hours: Vec<(i64, bool, i64, i64)> =
            sqlx::query_as("SELECT weekday, is_workday, start_min, end_min FROM work_hours")
                .fetch_all(db)
                .await?;
        let shifts: Vec<Shift> =
            sqlx::query_as("SELECT id, name, start_min, end_min, active FROM shifts")
                .fetch_all(db)
                .await?;
        let rows: Vec<(i64, String, Option<i64>)> = sqlx::query_as(
            "SELECT employee_id, work_date, shift_id FROM shift_assignments WHERE work_date BETWEEN ? AND ?",
        )
        .bind(fmt_date(start))
        .bind(fmt_date(end))
        .fetch_all(db)
        .await?;
        let holiday_rows: Vec<(String, Option<i64>, String)> = sqlx::query_as(
            "SELECT date, location_id, name FROM holidays WHERE observed = 1 AND date BETWEEN ? AND ? ORDER BY id",
        )
        .bind(fmt_date(start))
        .bind(fmt_date(end))
        .fetch_all(db)
        .await?;
        let mut holidays: HashMap<Date, Vec<(Option<i64>, String)>> = HashMap::new();
        for (d, loc, name) in holiday_rows {
            if let Some(d) = parse_date(&d) {
                holidays.entry(d).or_default().push((loc, name));
            }
        }
        let locations: Vec<(i64, i64)> = sqlx::query_as("SELECT id, location_id FROM employees")
            .fetch_all(db)
            .await?;
        Ok(Self {
            hours: hours
                .into_iter()
                .map(|(wd, on, s, e)| {
                    (
                        wd,
                        on.then_some(Schedule {
                            start_min: s as i32,
                            end_min: e as i32,
                        }),
                    )
                })
                .collect(),
            shifts: shifts.into_iter().map(|s| (s.id, s)).collect(),
            assigned: rows
                .into_iter()
                .filter_map(|(e, d, s)| parse_date(&d).map(|d| ((e, d), s)))
                .collect(),
            holidays,
            locations: locations.into_iter().collect(),
        })
    }

    pub fn day(&self, employee_id: i64, date: Date) -> Planned {
        match self.assigned.get(&(employee_id, date)) {
            Some(None) => Planned {
                kind: "off",
                shift_id: None,
                shift_name: None,
                schedule: None,
                holiday: None,
            },
            Some(Some(id)) => match self.shifts.get(id) {
                Some(s) => Planned {
                    kind: "shift",
                    shift_id: Some(s.id),
                    shift_name: Some(s.name.clone()),
                    schedule: Some(Schedule {
                        start_min: s.start_min as i32,
                        end_min: s.end_min as i32,
                    }),
                    holiday: None,
                },
                None => self.unassigned_day(employee_id, date),
            },
            None => self.unassigned_day(employee_id, date),
        }
    }

    /// An assigned shift wins over a holiday; otherwise an observed holiday for
    /// everyone or for the employee's location makes the day off.
    fn unassigned_day(&self, employee_id: i64, date: Date) -> Planned {
        let loc = self.locations.get(&employee_id).copied();
        let holiday = self.holidays.get(&date).and_then(|hs| {
            hs.iter()
                .find(|(l, _)| l.is_none() || *l == loc)
                .map(|(_, n)| n.clone())
        });
        match holiday {
            Some(name) => Planned {
                kind: "holiday",
                shift_id: None,
                shift_name: None,
                schedule: None,
                holiday: Some(name),
            },
            None => self.default_day(date),
        }
    }

    fn default_day(&self, date: Date) -> Planned {
        let schedule = self.hours.get(&weekday_num(date)).copied().flatten();
        Planned {
            kind: if schedule.is_some() { "default" } else { "off" },
            shift_id: None,
            shift_name: None,
            schedule,
            holiday: None,
        }
    }
}

// ---- Shifts -----------------------------------------------------------------

async fn list_shifts(
    State(state): State<AppState>,
    _user: CurrentUser,
) -> ApiResult<Json<Vec<Shift>>> {
    Ok(Json(
        sqlx::query_as::<_, Shift>("SELECT id, name, start_min, end_min, active FROM shifts WHERE active = 1 ORDER BY start_min, id")
            .fetch_all(&state.db)
            .await?,
    ))
}

#[derive(Deserialize)]
struct ShiftBody {
    name: String,
    start_min: i64,
    end_min: i64,
}

fn check_shift(b: &ShiftBody) -> ApiResult<String> {
    let name = required_text(&b.name, "name", 40)?;
    if !(0..1440).contains(&b.start_min) {
        return Err(ApiError::invalid("start_min"));
    }
    if !(0..1440).contains(&b.end_min) || b.end_min == b.start_min {
        return Err(ApiError::invalid("end_min"));
    }
    Ok(name)
}

async fn create_shift(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    JsonBody(b): JsonBody<ShiftBody>,
) -> ApiResult<Json<Value>> {
    let name = check_shift(&b)?;
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO shifts (name, start_min, end_min) VALUES (?, ?, ?) RETURNING id",
    )
    .bind(&name)
    .bind(b.start_min)
    .bind(b.end_min)
    .fetch_one(&mut *tx)
    .await?;
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "shift.created",
        Some(("shift", id)),
        json!({ "name": name }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "id": id })))
}

async fn update_shift(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<i64>,
    JsonBody(b): JsonBody<ShiftBody>,
) -> ApiResult<Json<Value>> {
    let name = check_shift(&b)?;
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    let r = sqlx::query(
        "UPDATE shifts SET name = ?, start_min = ?, end_min = ? WHERE id = ? AND active = 1",
    )
    .bind(&name)
    .bind(b.start_min)
    .bind(b.end_min)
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
        "shift.updated",
        Some(("shift", id)),
        json!({ "name": name }),
    )
    .await?;
    tx.commit().await?;
    Ok(ok())
}

async fn delete_shift(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<i64>,
) -> ApiResult<Json<Value>> {
    let biz = business(&state.db).await?;
    let today = local_date(state.clock.now(), &biz.timezone);
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    sqlx::query("UPDATE shifts SET active = 0 WHERE id = ?")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    // Future cells using this shift fall back to the default work hours.
    sqlx::query("DELETE FROM shift_assignments WHERE shift_id = ? AND work_date >= ?")
        .bind(id)
        .bind(fmt_date(today))
        .execute(&mut *tx)
        .await?;
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "shift.deleted",
        Some(("shift", id)),
        json!({}),
    )
    .await?;
    tx.commit().await?;
    Ok(ok())
}

// ---- Weekly schedule --------------------------------------------------------

#[derive(Deserialize)]
struct WeekQuery {
    start: Option<String>,
    location_id: Option<i64>,
}

#[derive(Serialize)]
struct WeekRow {
    employee_id: i64,
    name: String,
    position: String,
    has_photo: bool,
    days: Vec<Planned>,
}

async fn week_of(state: &AppState, start: Option<&str>) -> ApiResult<Date> {
    let biz = business(&state.db).await?;
    let d = match start {
        Some(s) => parse_date(s).ok_or(ApiError::invalid("start"))?,
        None => local_date(state.clock.now(), &biz.timezone),
    };
    Ok(week_start(d))
}

async fn get_schedule(
    State(state): State<AppState>,
    AdminUser(_): AdminUser,
    Query(q): Query<WeekQuery>,
) -> ApiResult<Json<Value>> {
    let start = week_of(&state, q.start.as_deref()).await?;
    let end = start + Duration::days(6);
    let planner = Planner::load(&state.db, start, end).await?;
    let emps: Vec<(i64, String, String, bool)> = sqlx::query_as(
        "SELECT e.id, u.name, e.position, e.photo_path IS NOT NULL FROM employees e JOIN users u ON u.id = e.user_id
         WHERE e.active = 1 AND (?1 IS NULL OR e.location_id = ?1) ORDER BY u.name COLLATE NOCASE",
    )
    .bind(q.location_id)
    .fetch_all(&state.db)
    .await?;
    let rows: Vec<WeekRow> = emps
        .into_iter()
        .map(|(id, name, position, has_photo)| WeekRow {
            employee_id: id,
            name,
            position,
            has_photo,
            days: (0..7)
                .map(|i| planner.day(id, start + Duration::days(i)))
                .collect(),
        })
        .collect();
    let dates: Vec<String> = (0..7)
        .map(|i| fmt_date(start + Duration::days(i)))
        .collect();
    Ok(Json(
        json!({ "start": fmt_date(start), "dates": dates, "rows": rows }),
    ))
}

async fn my_schedule(
    State(state): State<AppState>,
    emp: EmployeeUser,
    Query(q): Query<WeekQuery>,
) -> ApiResult<Json<Value>> {
    let start = week_of(&state, q.start.as_deref()).await?;
    let planner = Planner::load(&state.db, start, start + Duration::days(6)).await?;
    let days: Vec<Value> = (0..7)
        .map(|i| {
            let d = start + Duration::days(i);
            json!({ "date": fmt_date(d), "plan": planner.day(emp.employee_id, d) })
        })
        .collect();
    Ok(Json(json!({ "start": fmt_date(start), "days": days })))
}

#[derive(Deserialize)]
struct Cell {
    employee_id: i64,
    work_date: String,
    /// `"default"`, `"off"` or a shift id.
    value: Value,
}

#[derive(Deserialize)]
struct PutSchedule {
    cells: Vec<Cell>,
}

async fn put_schedule(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    JsonBody(b): JsonBody<PutSchedule>,
) -> ApiResult<Json<Value>> {
    if b.cells.len() > 2000 {
        return Err(ApiError::invalid("cells"));
    }
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    for c in &b.cells {
        let date = parse_date(&c.work_date).ok_or(ApiError::invalid("work_date"))?;
        match &c.value {
            Value::String(s) if s == "default" => {
                sqlx::query(
                    "DELETE FROM shift_assignments WHERE employee_id = ? AND work_date = ?",
                )
                .bind(c.employee_id)
                .bind(fmt_date(date))
                .execute(&mut *tx)
                .await?;
            }
            Value::String(s) if s == "off" => {
                sqlx::query(
                    "INSERT INTO shift_assignments (employee_id, work_date, shift_id) VALUES (?, ?, NULL)
                     ON CONFLICT DO UPDATE SET shift_id = NULL",
                )
                .bind(c.employee_id)
                .bind(fmt_date(date))
                .execute(&mut *tx)
                .await?;
            }
            Value::Number(n) => {
                let sid = n.as_i64().ok_or(ApiError::invalid("value"))?;
                let found: Option<i64> =
                    sqlx::query_scalar("SELECT id FROM shifts WHERE id = ? AND active = 1")
                        .bind(sid)
                        .fetch_optional(&mut *tx)
                        .await?;
                found.ok_or(ApiError::invalid("value"))?;
                sqlx::query(
                    "INSERT INTO shift_assignments (employee_id, work_date, shift_id) VALUES (?, ?, ?)
                     ON CONFLICT DO UPDATE SET shift_id = excluded.shift_id",
                )
                .bind(c.employee_id)
                .bind(fmt_date(date))
                .bind(sid)
                .execute(&mut *tx)
                .await?;
            }
            _ => return Err(ApiError::invalid("value")),
        }
    }
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "schedule.updated",
        None,
        json!({ "cells": b.cells.len() }),
    )
    .await?;
    tx.commit().await?;
    Ok(ok())
}

#[derive(Deserialize)]
struct CopyBody {
    start: String,
}

/// Copy last week's cells onto this week (replacing this week's cells).
async fn copy_week(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    JsonBody(b): JsonBody<CopyBody>,
) -> ApiResult<Json<Value>> {
    let start = week_of(&state, Some(&b.start)).await?;
    let prev = start - Duration::days(7);
    let now = state.clock.now();
    let mut tx = state.db.begin().await?;
    sqlx::query("DELETE FROM shift_assignments WHERE work_date BETWEEN ? AND ?")
        .bind(fmt_date(start))
        .bind(fmt_date(start + Duration::days(6)))
        .execute(&mut *tx)
        .await?;
    let r = sqlx::query(
        "INSERT INTO shift_assignments (employee_id, work_date, shift_id)
         SELECT a.employee_id, date(a.work_date, '+7 days'), a.shift_id FROM shift_assignments a
         JOIN employees e ON e.id = a.employee_id
         WHERE e.active = 1 AND a.work_date BETWEEN ? AND ?",
    )
    .bind(fmt_date(prev))
    .bind(fmt_date(prev + Duration::days(6)))
    .execute(&mut *tx)
    .await?;
    activity::log(
        &mut tx,
        now,
        Some(admin.id),
        "schedule.copied",
        None,
        json!({ "start": fmt_date(start) }),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({ "copied": r.rows_affected() })))
}
