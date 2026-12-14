//! Survey answers: validation and the tallies shown on the results page.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Choice,
    Text,
    Scale,
}

impl Kind {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "choice" => Some(Self::Choice),
            "text" => Some(Self::Text),
            "scale" => Some(Self::Scale),
            _ => None,
        }
    }
}

/// Scale questions run from 1 to 5.
pub const SCALE: [&str; 5] = ["1", "2", "3", "4", "5"];

pub fn valid_answer(kind: Kind, options: &[String], value: &str) -> bool {
    match kind {
        Kind::Choice => options.iter().any(|o| o == value),
        Kind::Scale => SCALE.contains(&value),
        Kind::Text => {
            let n = value.trim().chars().count();
            (1..=300).contains(&n)
        }
    }
}

/// Count per option, in option order, zeros included.
pub fn tally(options: &[String], values: &[&str]) -> Vec<(String, i64)> {
    options
        .iter()
        .map(|o| (o.clone(), values.iter().filter(|v| **v == o).count() as i64))
        .collect()
}

/// Mean of scale answers, rounded to one decimal.
pub fn average(values: &[&str]) -> Option<f64> {
    let nums: Vec<f64> = values
        .iter()
        .filter_map(|v| v.parse::<f64>().ok())
        .collect();
    if nums.is_empty() {
        return None;
    }
    let mean = nums.iter().sum::<f64>() / nums.len() as f64;
    Some((mean * 10.0).round() / 10.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn answers_are_checked_by_kind() {
        let o = opts(&["S", "M", "L"]);
        assert!(valid_answer(Kind::Choice, &o, "M"));
        assert!(!valid_answer(Kind::Choice, &o, "XL"));
        assert!(valid_answer(Kind::Scale, &o, "5"));
        assert!(!valid_answer(Kind::Scale, &o, "6"));
        assert!(!valid_answer(Kind::Scale, &o, "0"));
        assert!(valid_answer(Kind::Text, &o, "32"));
        assert!(!valid_answer(Kind::Text, &o, "   "));
        assert!(!valid_answer(Kind::Text, &o, &"x".repeat(301)));
    }

    #[test]
    fn tally_keeps_order_and_zeros() {
        let o = opts(&["S", "M", "L"]);
        assert_eq!(
            tally(&o, &["M", "M", "L"]),
            vec![("S".into(), 0), ("M".into(), 2), ("L".into(), 1)]
        );
    }

    #[test]
    fn average_rounds_to_one_decimal() {
        assert_eq!(average(&["5", "4", "3"]), Some(4.0));
        assert_eq!(average(&["5", "4", "4"]), Some(4.3));
        assert_eq!(average(&[]), None);
    }
}
