//! Exact integer spellings in input files. Discard only zero digits when
//! shifting a decimal point. In particular, never round through a double.

pub(super) fn unsigned(s: &str) -> Option<u64> {
    let s = s.trim();
    if let Ok(n) = s.parse::<u64>() {
        return Some(n);
    }
    let mantissa = s.strip_prefix(['+', '-']).unwrap_or(s);
    let (base, exponent) = match mantissa.split_once(['e', 'E']) {
        Some((base, e)) => {
            let digits = e.strip_prefix(['+', '-']).unwrap_or(e);
            if digits.is_empty() || !digits.bytes().all(|c| c.is_ascii_digit()) {
                return None;
            }
            (base, Some(e))
        }
        None => (mantissa, None),
    };
    let (whole, frac) = base.split_once('.').unwrap_or((base, ""));
    let digits = [whole, frac].concat();
    if digits.is_empty() || !digits.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let significant = digits.trim_start_matches('0');
    if significant.is_empty() {
        return Some(0);
    }
    if s.starts_with('-') {
        return None;
    }
    let core = significant.trim_end_matches('0');
    let trailing = significant.len() - core.len();
    let shift = exponent
        .unwrap_or("0")
        .parse::<i64>()
        .ok()?
        .checked_sub(i64::try_from(frac.len()).ok()?)?
        .checked_add(i64::try_from(trailing).ok()?)?;
    let zeros = u32::try_from(shift).ok()?;
    core.parse::<u64>()
        .ok()?
        .checked_mul(10u64.checked_pow(zeros)?)
}

#[cfg(test)]
mod tests {
    use super::super::{interval, Document, Model};
    use super::unsigned;
    use std::path::Path;

    #[test]
    fn exact_integral_spellings() {
        for (s, n) in [
            ("+2.5e6", 2_500_000),
            ("01000.00E-3", 1),
            (".01e+4", 100),
            ("1.", 1),
            ("0e9999999999999999999999", 0),
            ("-0.0000", 0),
            ("9007199254740993.0", 9_007_199_254_740_993),
            ("92233720368547758070e-1", i64::MAX as u64),
            ("18446744073709551615", u64::MAX),
            ("1844674407370955161.5e1", u64::MAX),
        ] {
            assert_eq!(unsigned(s), Some(n), "{s}");
        }
        for s in [
            "1.000000000000000000001",
            "9.99999999999999999999",
            "-1",
            "1e-9999",
            "18446744073709551616",
            "1844674407370955162e1",
            "2e+",
            "2e3.4",
            "1.2.3",
            ".",
            "nan",
            "inf",
            "",
            "+-2",
            "0e",
            "1e9999999999999999999999999",
        ] {
            assert_eq!(unsigned(s), None, "{s}");
        }
        assert!(interval("-0.0").is_err());
    }

    #[test]
    fn parse_fresh_and_add_counts_without_simulating_long_runs() {
        let path = Path::new("tests/fixtures/pair/short.inp");
        let model = |value: &str| {
            let text = include_str!("../../tests/fixtures/pair/short.inp")
                .replace("nItr = 11", &format!("nItr = {value}"));
            let doc = Document::parse(&text)?;
            Model::compile(path, text, doc)
        };
        let schedule = |value: &str| {
            Document::parse_add(&format!(
                "start parameters\nnItr=2.5e6\ntrajWrite={value}\nend parameters"
            ))
            .unwrap()
            .parameters
        };
        let large = "9.007199254740993e15";
        let fractional = "1000.0000000000000001";
        assert!(model(fractional).is_err());
        assert!(model("11")
            .unwrap()
            .apply_schedule(schedule(fractional))
            .is_err());
        let base = model(large).unwrap();
        assert_eq!(base.n, 9_007_199_254_740_993);
        let changed = base.apply_schedule(schedule(large)).unwrap();
        assert_eq!(
            (changed.n, changed.traj_write),
            (2_500_000, 9_007_199_254_740_993)
        );
    }
}
