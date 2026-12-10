//! Dates and times. Stored timestamps are UTC (RFC 3339); work days and
//! displayed times use the business time zone. Indonesia has no daylight
//! saving time, so the three zones are fixed offsets.

use time::format_description::well_known::Rfc3339;
use time::macros::format_description;
use time::{Date, Duration, OffsetDateTime, PrimitiveDateTime, Time, UtcOffset};

pub const TIMEZONES: [&str; 3] = ["Asia/Jakarta", "Asia/Makassar", "Asia/Jayapura"];

/// UTC offset of a business time zone (WIB +7, WITA +8, WIT +9).
pub fn offset(tz: &str) -> UtcOffset {
    let hours = match tz {
        "Asia/Makassar" => 8,
        "Asia/Jayapura" => 9,
        _ => 7,
    };
    UtcOffset::from_hms(hours, 0, 0).expect("valid offset")
}

pub fn fmt_ts(t: OffsetDateTime) -> String {
    let t = t
        .to_offset(UtcOffset::UTC)
        .replace_nanosecond(0)
        .expect("zero nanos");
    t.format(&Rfc3339).expect("format timestamp")
}

pub fn parse_ts(s: &str) -> Option<OffsetDateTime> {
    OffsetDateTime::parse(s, &Rfc3339).ok()
}

pub fn fmt_date(d: Date) -> String {
    d.format(format_description!("[year]-[month]-[day]"))
        .expect("format date")
}

pub fn parse_date(s: &str) -> Option<Date> {
    Date::parse(s, format_description!("[year]-[month]-[day]")).ok()
}

/// Calendar date at `t` in the business time zone.
pub fn local_date(t: OffsetDateTime, tz: &str) -> Date {
    t.to_offset(offset(tz)).date()
}

/// Minutes after local midnight of `t`'s local date.
pub fn local_minutes(t: OffsetDateTime, tz: &str) -> i32 {
    let l = t.to_offset(offset(tz));
    l.hour() as i32 * 60 + l.minute() as i32
}

/// The UTC instant for `minutes` after midnight of local `date` (minutes may exceed 1440).
pub fn at_local(date: Date, minutes: i32, tz: &str) -> OffsetDateTime {
    let midnight = PrimitiveDateTime::new(date, Time::MIDNIGHT).assume_offset(offset(tz));
    (midnight + Duration::minutes(minutes as i64)).to_offset(UtcOffset::UTC)
}

/// ISO weekday: 1 = Monday ... 7 = Sunday.
pub fn weekday_num(d: Date) -> i64 {
    d.weekday().number_from_monday() as i64
}

/// Monday of the week containing `d`.
pub fn week_start(d: Date) -> Date {
    d - Duration::days(weekday_num(d) - 1)
}

/// First and last day of a month.
pub fn month_bounds(year: i32, month: u8) -> Option<(Date, Date)> {
    let m = time::Month::try_from(month).ok()?;
    let first = Date::from_calendar_date(year, m, 1).ok()?;
    let last = Date::from_calendar_date(year, m, m.length(year)).ok()?;
    Some((first, last))
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::{date, datetime};

    #[test]
    fn local_date_uses_business_zone() {
        // 18:00 UTC on 9 Dec is 01:00 WIB on 10 Dec.
        let t = datetime!(2026-12-09 18:00 UTC);
        assert_eq!(local_date(t, "Asia/Jakarta"), date!(2026 - 12 - 10));
        assert_eq!(local_minutes(t, "Asia/Jakarta"), 60);
        assert_eq!(local_minutes(t, "Asia/Jayapura"), 180);
    }

    #[test]
    fn at_local_handles_next_day_minutes() {
        let t = at_local(date!(2026 - 12 - 10), 1440 + 120, "Asia/Jakarta");
        assert_eq!(t, datetime!(2026-12-10 19:00 UTC));
    }

    #[test]
    fn roundtrip() {
        let t = datetime!(2026-12-10 01:02:03.5 UTC);
        assert_eq!(fmt_ts(t), "2026-12-10T01:02:03Z");
        assert_eq!(
            parse_ts("2026-12-10T01:02:03Z").unwrap(),
            datetime!(2026-12-10 01:02:03 UTC)
        );
        assert_eq!(fmt_date(date!(2026 - 01 - 05)), "2026-01-05");
        assert_eq!(week_start(date!(2026 - 12 - 10)), date!(2026 - 12 - 07));
        assert_eq!(
            month_bounds(2028, 2).unwrap(),
            (date!(2028 - 02 - 01), date!(2028 - 02 - 29))
        );
    }
}
