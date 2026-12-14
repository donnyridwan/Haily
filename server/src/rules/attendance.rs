//! Attendance rules: schedules, lateness, overnight shifts, GPS checks, daily status.

use serde::Serialize;

pub const DAY: i32 = 1440;

/// Planned working time for one work day. `end_min <= start_min` means the
/// shift ends the next day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Schedule {
    pub start_min: i32,
    pub end_min: i32,
}

impl Schedule {
    pub fn overnight(&self) -> bool {
        self.end_min <= self.start_min
    }
    /// End in minutes after the start of the work day (may exceed 1440).
    pub fn end_rel(&self) -> i32 {
        if self.overnight() {
            self.end_min + DAY
        } else {
            self.end_min
        }
    }
}

/// Minutes late. Within the grace period nothing counts; past it, lateness
/// is counted from the scheduled start. `in_rel` is minutes after the start of
/// the work day (may exceed 1440 for an overnight shift).
pub fn late_minutes(s: Schedule, in_rel: i32, grace: i32) -> i32 {
    if in_rel > s.start_min + grace {
        in_rel - s.start_min
    } else {
        0
    }
}

/// Minutes left before the scheduled end when clocking out early.
pub fn early_minutes(s: Schedule, out_rel: i32) -> i32 {
    (s.end_rel() - out_rel).max(0)
}

/// Which work day a clock-in belongs to.
///
/// Normally today. But a night-shift worker clocking in after midnight for
/// yesterday's overnight shift (still running, not yet clocked in) belongs to
/// yesterday, unless today's own shift has already started.
pub fn clock_in_day(
    now_min: i32,
    yesterday: Option<Schedule>,
    yesterday_clocked_in: bool,
    today: Option<Schedule>,
) -> DayChoice {
    if let Some(y) = yesterday
        && y.overnight()
        && !yesterday_clocked_in
        && now_min < y.end_min
        && today.is_none_or(|t| now_min < t.start_min - 120)
    {
        return DayChoice::Yesterday;
    }
    DayChoice::Today
}

/// Which open record a clock-out closes.
///
/// An overnight shift's record from yesterday is closed if still open; otherwise
/// today's open record. A day-shift record left open yesterday stays open
/// ("not clocked out") and is not closed by today's clock-out.
pub fn clock_out_day(yesterday_open_overnight: bool, today_open: bool) -> Option<DayChoice> {
    if today_open {
        Some(DayChoice::Today)
    } else if yesterday_open_overnight {
        Some(DayChoice::Yesterday)
    } else {
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DayChoice {
    Today,
    Yesterday,
}

/// Great-circle distance in metres.
pub fn haversine_m(lat1: f64, lng1: f64, lat2: f64, lng2: f64) -> f64 {
    let r = 6_371_000.0_f64;
    let (p1, p2) = (lat1.to_radians(), lat2.to_radians());
    let dp = (lat2 - lat1).to_radians();
    let dl = (lng2 - lng1).to_radians();
    let a = (dp / 2.0).sin().powi(2) + p1.cos() * p2.cos() * (dl / 2.0).sin().powi(2);
    2.0 * r * a.sqrt().asin()
}

pub struct Fix {
    pub lat: Option<f64>,
    pub lng: Option<f64>,
    pub accuracy_m: Option<f64>,
    pub mock: bool,
}

pub struct Place {
    pub lat: Option<f64>,
    pub lng: Option<f64>,
    pub radius_m: f64,
}

/// Flags for a clock-in/out position, and the distance when known.
pub fn position_flags(
    fix: &Fix,
    place: &Place,
    max_accuracy_m: f64,
    validate: bool,
) -> (Vec<&'static str>, Option<f64>) {
    let mut flags = Vec::new();
    let mut distance = None;
    match (fix.lat, fix.lng) {
        (Some(lat), Some(lng)) => {
            if fix.accuracy_m.is_some_and(|a| a > max_accuracy_m) {
                flags.push("low_accuracy");
            }
            if let (Some(plat), Some(plng)) = (place.lat, place.lng) {
                let d = haversine_m(lat, lng, plat, plng);
                distance = Some(d.round());
                if validate && d > place.radius_m {
                    flags.push("outside");
                }
            }
        }
        _ => flags.push("no_location"),
    }
    if fix.mock {
        flags.push("mock");
    }
    (flags, distance)
}

/// One day's status, always shown with a word in the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DayStatus {
    Present,
    Late,
    Absent,
    Alfa,
    Leave,
    Permit,
    Sick,
    Off,
    /// Scheduled today but not clocked in yet.
    NotYet,
    /// In the future.
    Upcoming,
}

pub struct DayFacts<'a> {
    pub scheduled: bool,
    pub clocked_in: bool,
    pub late_minutes: i32,
    pub unexcused: bool,
    /// Category of an approved leave/permit covering the day.
    pub leave_category: Option<&'a str>,
    /// The day (or its shift) is over.
    pub past: bool,
    pub future: bool,
}

pub fn day_status(f: &DayFacts) -> DayStatus {
    if f.unexcused {
        return DayStatus::Alfa;
    }
    if f.clocked_in {
        return if f.late_minutes > 0 {
            DayStatus::Late
        } else {
            DayStatus::Present
        };
    }
    match f.leave_category {
        Some("leave") => return DayStatus::Leave,
        Some("sick") => return DayStatus::Sick,
        Some(_) => return DayStatus::Permit,
        None => {}
    }
    if !f.scheduled {
        return DayStatus::Off;
    }
    if f.future {
        DayStatus::Upcoming
    } else if f.past {
        DayStatus::Absent
    } else {
        DayStatus::NotYet
    }
}

/// Employees may ask to correct attendance for the last 7 days, not today or later.
pub fn correction_window(date: time::Date, today: time::Date) -> Result<(), &'static str> {
    if date >= today {
        Err("request.correction_future")
    } else if (today - date).whole_days() > 7 {
        Err("request.correction_too_old")
    } else {
        Ok(())
    }
}

/// Parse `HH:MM` or `HH.MM` into minutes after midnight.
pub fn parse_hm(s: &str) -> Option<i32> {
    let (h, m) = s.trim().split_once([':', '.'])?;
    let (h, m): (i32, i32) = (h.parse().ok()?, m.parse().ok()?);
    ((0..24).contains(&h) && (0..60).contains(&m)).then_some(h * 60 + m)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAYSHIFT: Schedule = Schedule {
        start_min: 480,
        end_min: 1020,
    };
    const NIGHT: Schedule = Schedule {
        start_min: 22 * 60,
        end_min: 6 * 60,
    };

    #[test]
    fn within_grace_is_not_late() {
        assert_eq!(late_minutes(DAYSHIFT, 480, 10), 0);
        assert_eq!(late_minutes(DAYSHIFT, 490, 10), 0);
        assert_eq!(late_minutes(DAYSHIFT, 470, 10), 0);
    }

    #[test]
    fn past_grace_counts_from_start() {
        assert_eq!(late_minutes(DAYSHIFT, 491, 10), 11);
        assert_eq!(late_minutes(DAYSHIFT, 540, 0), 60);
    }

    #[test]
    fn overnight_shift_late_after_midnight() {
        // Clock-in at 00:30 for a 22:00 shift = 150 minutes late.
        assert_eq!(late_minutes(NIGHT, DAY + 30, 10), 150);
        assert!(NIGHT.overnight());
        assert_eq!(NIGHT.end_rel(), DAY + 360);
    }

    #[test]
    fn early_leave() {
        assert_eq!(early_minutes(DAYSHIFT, 1000), 20);
        assert_eq!(early_minutes(DAYSHIFT, 1030), 0);
        // Night shift, leaving 05:00 next day = 60 early.
        assert_eq!(early_minutes(NIGHT, DAY + 300), 60);
        assert_eq!(early_minutes(NIGHT, DAY + 400), 0);
    }

    #[test]
    fn night_worker_clocking_in_after_midnight_belongs_to_yesterday() {
        assert_eq!(
            clock_in_day(30, Some(NIGHT), false, Some(NIGHT)),
            DayChoice::Yesterday
        );
        // Already clocked in yesterday: a new clock-in is for today.
        assert_eq!(
            clock_in_day(30, Some(NIGHT), true, Some(NIGHT)),
            DayChoice::Today
        );
        // Yesterday's shift is over.
        assert_eq!(
            clock_in_day(7 * 60, Some(NIGHT), false, Some(NIGHT)),
            DayChoice::Today
        );
        // Day shift yesterday: always today.
        assert_eq!(
            clock_in_day(30, Some(DAYSHIFT), false, Some(DAYSHIFT)),
            DayChoice::Today
        );
    }

    #[test]
    fn clock_out_after_midnight_closes_yesterdays_night_shift() {
        assert_eq!(clock_out_day(true, false), Some(DayChoice::Yesterday));
        assert_eq!(clock_out_day(false, true), Some(DayChoice::Today));
        assert_eq!(clock_out_day(false, false), None);
    }

    #[test]
    fn distance_and_flags() {
        // About 111 m per 0.001 degree of latitude.
        let d = haversine_m(-6.2, 106.8, -6.201, 106.8);
        assert!((d - 111.2).abs() < 1.0, "{d}");
        let place = Place {
            lat: Some(-6.2),
            lng: Some(106.8),
            radius_m: 100.0,
        };
        let near = Fix {
            lat: Some(-6.2003),
            lng: Some(106.8),
            accuracy_m: Some(15.0),
            mock: false,
        };
        assert_eq!(
            position_flags(&near, &place, 100.0, true).0,
            Vec::<&str>::new()
        );
        let far = Fix {
            lat: Some(-6.203),
            lng: Some(106.8),
            accuracy_m: Some(250.0),
            mock: true,
        };
        let (flags, dist) = position_flags(&far, &place, 100.0, true);
        assert_eq!(flags, vec!["low_accuracy", "outside", "mock"]);
        assert_eq!(dist, Some(334.0));
        // Location check off: distance is still recorded but not flagged.
        assert_eq!(
            position_flags(&far, &place, 100.0, false).0,
            vec!["low_accuracy", "mock"]
        );
        let none = Fix {
            lat: None,
            lng: None,
            accuracy_m: None,
            mock: false,
        };
        assert_eq!(
            position_flags(&none, &place, 100.0, true).0,
            vec!["no_location"]
        );
    }

    #[test]
    fn status_priority() {
        let base = DayFacts {
            scheduled: true,
            clocked_in: false,
            late_minutes: 0,
            unexcused: false,
            leave_category: None,
            past: true,
            future: false,
        };
        assert_eq!(day_status(&base), DayStatus::Absent);
        assert_eq!(
            day_status(&DayFacts {
                unexcused: true,
                ..base
            }),
            DayStatus::Alfa
        );
        assert_eq!(
            day_status(&DayFacts {
                clocked_in: true,
                ..base
            }),
            DayStatus::Present
        );
        assert_eq!(
            day_status(&DayFacts {
                clocked_in: true,
                late_minutes: 5,
                ..base
            }),
            DayStatus::Late
        );
        assert_eq!(
            day_status(&DayFacts {
                leave_category: Some("sick"),
                ..base
            }),
            DayStatus::Sick
        );
        assert_eq!(
            day_status(&DayFacts {
                leave_category: Some("leave"),
                ..base
            }),
            DayStatus::Leave
        );
        assert_eq!(
            day_status(&DayFacts {
                leave_category: Some("permit"),
                ..base
            }),
            DayStatus::Permit
        );
        assert_eq!(
            day_status(&DayFacts {
                scheduled: false,
                ..base
            }),
            DayStatus::Off
        );
        assert_eq!(
            day_status(&DayFacts {
                past: false,
                ..base
            }),
            DayStatus::NotYet
        );
        assert_eq!(
            day_status(&DayFacts {
                past: false,
                future: true,
                ..base
            }),
            DayStatus::Upcoming
        );
    }

    #[test]
    fn parses_times() {
        assert_eq!(parse_hm("08:00"), Some(480));
        assert_eq!(parse_hm("17.30"), Some(1050));
        assert_eq!(parse_hm("24:00"), None);
        assert_eq!(parse_hm("x"), None);
    }

    #[test]
    fn correction_window_is_the_last_seven_days() {
        use time::macros::date;
        let today = date!(2026 - 12 - 14);
        assert_eq!(correction_window(date!(2026 - 12 - 13), today), Ok(()));
        assert_eq!(correction_window(date!(2026 - 12 - 07), today), Ok(()));
        assert_eq!(
            correction_window(date!(2026 - 12 - 06), today),
            Err("request.correction_too_old")
        );
        assert_eq!(
            correction_window(today, today),
            Err("request.correction_future")
        );
        assert_eq!(
            correction_window(date!(2026 - 12 - 15), today),
            Err("request.correction_future")
        );
    }
}
