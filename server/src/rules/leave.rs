//! Leave balance rules. Quota resets on 1 January; unused days do not carry over.

use time::{Date, Duration};

/// Count the days in `start..=end` for which `is_workday` is true. Leave only
/// uses up scheduled working days (weekends and days off are free).
pub fn working_days(start: Date, end: Date, mut is_workday: impl FnMut(Date) -> bool) -> i64 {
    let mut n = 0;
    let mut d = start;
    while d <= end {
        if is_workday(d) {
            n += 1;
        }
        d += Duration::days(1);
    }
    n
}

/// Days of `start..=end` that fall in `year` and are working days.
pub fn days_in_year(
    start: Date,
    end: Date,
    year: i32,
    is_workday: impl FnMut(Date) -> bool,
) -> i64 {
    let (Ok(first), Ok(last)) = (
        Date::from_ordinal_date(year, 1),
        Date::from_calendar_date(year, time::Month::December, 31),
    ) else {
        return 0;
    };
    let s = start.max(first);
    let e = end.min(last);
    if s > e {
        0
    } else {
        working_days(s, e, is_workday)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct Balance {
    pub quota: i64,
    pub used: i64,
    pub pending: i64,
    pub remaining: i64,
}

pub fn balance(quota: i64, used: i64, pending: i64) -> Balance {
    Balance {
        quota,
        used,
        pending,
        remaining: quota - used,
    }
}

/// A request is over quota when it needs more days than remain after
/// approved and pending requests. It may still be sent (with a warning).
pub fn over_quota(b: Balance, requested: i64) -> bool {
    requested > b.remaining - b.pending
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::Weekday;
    use time::macros::date;

    fn mon_sat(d: Date) -> bool {
        d.weekday() != Weekday::Sunday
    }

    #[test]
    fn skips_days_off() {
        // Thu 10 Dec .. Tue 15 Dec 2026 = 6 days, one Sunday.
        assert_eq!(
            working_days(date!(2026 - 12 - 10), date!(2026 - 12 - 15), mon_sat),
            5
        );
        assert_eq!(
            working_days(date!(2026 - 12 - 13), date!(2026 - 12 - 13), mon_sat),
            0
        );
    }

    #[test]
    fn splits_across_new_year() {
        let s = date!(2026 - 12 - 30);
        let e = date!(2027 - 01 - 02);
        assert_eq!(days_in_year(s, e, 2026, mon_sat), 2);
        assert_eq!(days_in_year(s, e, 2027, mon_sat), 2);
        assert_eq!(days_in_year(s, e, 2028, mon_sat), 0);
    }

    #[test]
    fn balance_and_over_quota() {
        let b = balance(12, 10, 1);
        assert_eq!(b.remaining, 2);
        assert!(!over_quota(b, 1));
        assert!(over_quota(b, 2));
    }
}
