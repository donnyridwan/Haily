//! National holidays and collective leave (cuti bersama) that ship with the app,
//! so "Isi libur nasional" works without any outside service.
//!
//! shortcut: dates copied from the SKB 3 Menteri (2027: SKB 1205/3/2 tahun 2026,
//! setneg.go.id; 2026: news summaries of the 2025 SKB). Add next year's list when
//! the government publishes it each September.

/// `(YYYY-MM-DD, name, "national" | "collective")`, sorted by date.
pub fn builtin(year: i32) -> &'static [(&'static str, &'static str, &'static str)] {
    match year {
        2026 => Y2026,
        2027 => Y2027,
        _ => &[],
    }
}

const Y2026: &[(&str, &str, &str)] = &[
    ("2026-01-01", "Tahun Baru 2026 Masehi", "national"),
    ("2026-01-16", "Isra Mikraj Nabi Muhammad SAW", "national"),
    ("2026-02-16", "Cuti bersama Tahun Baru Imlek", "collective"),
    ("2026-02-17", "Tahun Baru Imlek 2577 Kongzili", "national"),
    ("2026-03-18", "Cuti bersama Hari Suci Nyepi", "collective"),
    (
        "2026-03-19",
        "Hari Suci Nyepi (Tahun Baru Saka 1948)",
        "national",
    ),
    ("2026-03-20", "Cuti bersama Idulfitri", "collective"),
    ("2026-03-21", "Idulfitri 1447 Hijriah", "national"),
    ("2026-03-22", "Idulfitri 1447 Hijriah", "national"),
    ("2026-03-23", "Cuti bersama Idulfitri", "collective"),
    ("2026-03-24", "Cuti bersama Idulfitri", "collective"),
    ("2026-04-03", "Wafat Yesus Kristus", "national"),
    (
        "2026-04-05",
        "Kebangkitan Yesus Kristus (Paskah)",
        "national",
    ),
    ("2026-05-01", "Hari Buruh Internasional", "national"),
    ("2026-05-14", "Kenaikan Yesus Kristus", "national"),
    (
        "2026-05-15",
        "Cuti bersama Kenaikan Yesus Kristus",
        "collective",
    ),
    ("2026-05-27", "Iduladha 1447 Hijriah", "national"),
    ("2026-05-28", "Cuti bersama Iduladha", "collective"),
    ("2026-05-31", "Hari Raya Waisak 2570 BE", "national"),
    ("2026-06-01", "Hari Lahir Pancasila", "national"),
    (
        "2026-06-16",
        "1 Muharam Tahun Baru Islam 1448 Hijriah",
        "national",
    ),
    ("2026-08-17", "Proklamasi Kemerdekaan", "national"),
    ("2026-08-25", "Maulid Nabi Muhammad SAW", "national"),
    ("2026-12-24", "Cuti bersama Natal", "collective"),
    ("2026-12-25", "Hari Raya Natal", "national"),
];

const Y2027: &[(&str, &str, &str)] = &[
    ("2027-01-01", "Tahun Baru 2027 Masehi", "national"),
    ("2027-01-05", "Isra Mikraj Nabi Muhammad SAW", "national"),
    ("2027-02-05", "Cuti bersama Tahun Baru Imlek", "collective"),
    ("2027-02-06", "Tahun Baru Imlek 2578 Kongzili", "national"),
    (
        "2027-03-08",
        "Hari Suci Nyepi (Tahun Baru Saka 1949)",
        "national",
    ),
    ("2027-03-09", "Cuti bersama Idulfitri", "collective"),
    ("2027-03-10", "Idulfitri 1448 Hijriah", "national"),
    ("2027-03-11", "Idulfitri 1448 Hijriah", "national"),
    ("2027-03-12", "Cuti bersama Idulfitri", "collective"),
    ("2027-03-15", "Cuti bersama Idulfitri", "collective"),
    (
        "2027-03-25",
        "Cuti bersama Wafat Yesus Kristus",
        "collective",
    ),
    ("2027-03-26", "Wafat Yesus Kristus", "national"),
    (
        "2027-03-28",
        "Kebangkitan Yesus Kristus (Paskah)",
        "national",
    ),
    ("2027-05-01", "Hari Buruh Internasional", "national"),
    ("2027-05-06", "Kenaikan Yesus Kristus", "national"),
    ("2027-05-17", "Iduladha 1448 Hijriah", "national"),
    ("2027-05-18", "Cuti bersama Iduladha", "collective"),
    ("2027-05-19", "Cuti bersama Waisak", "collective"),
    ("2027-05-20", "Hari Raya Waisak 2571 BE", "national"),
    ("2027-06-01", "Hari Lahir Pancasila", "national"),
    (
        "2027-06-06",
        "1 Muharam Tahun Baru Islam 1449 Hijriah",
        "national",
    ),
    ("2027-08-15", "Maulid Nabi Muhammad SAW", "national"),
    ("2027-08-17", "Proklamasi Kemerdekaan", "national"),
    ("2027-12-24", "Cuti bersama Natal", "collective"),
    ("2027-12-25", "Hari Raya Natal", "national"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::timeutil::parse_date;

    #[test]
    fn builtin_lists_are_sorted_and_valid() {
        for year in [2026, 2027] {
            let list = builtin(year);
            assert!(!list.is_empty());
            let dates: Vec<_> = list
                .iter()
                .map(|(d, _, _)| parse_date(d).unwrap())
                .collect();
            assert!(dates.windows(2).all(|w| w[0] < w[1]), "{year} sorted");
            assert!(dates.iter().all(|d| d.year() == year));
            assert!(
                list.iter()
                    .all(|(_, _, k)| matches!(*k, "national" | "collective"))
            );
        }
        assert!(builtin(2026).contains(&("2026-12-25", "Hari Raya Natal", "national")));
        assert!(builtin(2031).is_empty());
    }
}
