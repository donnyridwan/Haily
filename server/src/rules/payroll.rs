//! Payroll is manual: take-home = base + allowances - deductions. No tax or
//! BPJS is calculated, and reference notes never change amounts.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Line {
    pub label: String,
    pub amount: i64,
}

pub fn take_home(base: i64, allowances: &[Line], deductions: &[Line]) -> i64 {
    let plus: i64 = allowances.iter().map(|l| l.amount).sum();
    let minus: i64 = deductions.iter().map(|l| l.amount).sum();
    base + plus - minus
}

/// Amounts must be whole, non-negative Rupiah below a sane ceiling.
pub fn valid_amount(v: i64) -> bool {
    (0..=10_000_000_000).contains(&v)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn l(label: &str, amount: i64) -> Line {
        Line {
            label: label.into(),
            amount,
        }
    }

    #[test]
    fn take_home_adds_and_subtracts() {
        let a = [l("Transport", 300_000), l("Makan", 450_000)];
        let d = [l("Kasbon", 200_000)];
        assert_eq!(take_home(4_000_000, &a, &d), 4_550_000);
        assert_eq!(take_home(0, &[], &[]), 0);
    }

    #[test]
    fn amounts_are_bounded() {
        assert!(valid_amount(0));
        assert!(!valid_amount(-1));
        assert!(!valid_amount(20_000_000_000));
    }
}
