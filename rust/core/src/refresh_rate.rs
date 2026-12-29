//! Display refresh-rate label: `%.2f` with Java Formatter's half-up rounding for a positive
//! finite rate, `unknown` otherwise. The display read itself stays in Java.

pub fn format_refresh_rate(rate: f32) -> Option<String> {
    if !rate.is_finite() || rate <= 0.0 {
        return Some("unknown".to_string());
    }
    if rate > 1_000_000_000.0 {
        return None;
    }
    let cents = ((rate as f64) * 100.0 + 0.5).floor();
    if !cents.is_finite() {
        return None;
    }
    let cents = cents as i64;
    Some(format!("{}.{:02}", cents / 100, cents % 100))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn common_refresh_rates_match_java_formatting() {
        assert_eq!(Some("59.94".to_string()), format_refresh_rate(59.94));
        assert_eq!(Some("60.00".to_string()), format_refresh_rate(60.0));
        assert_eq!(Some("23.98".to_string()), format_refresh_rate(23.976));
        assert_eq!(Some("120.00".to_string()), format_refresh_rate(120.0));
        assert_eq!(Some("24.00".to_string()), format_refresh_rate(24.0));
    }

    #[test]
    fn exact_halfway_rounds_up_like_half_up() {
        assert_eq!(Some("2.63".to_string()), format_refresh_rate(2.625));
        assert_eq!(Some("0.13".to_string()), format_refresh_rate(0.125));
    }

    #[test]
    fn invalid_rates_are_unknown() {
        assert_eq!(Some("unknown".to_string()), format_refresh_rate(0.0));
        assert_eq!(Some("unknown".to_string()), format_refresh_rate(-60.0));
        assert_eq!(Some("unknown".to_string()), format_refresh_rate(f32::NAN));
        assert_eq!(
            Some("unknown".to_string()),
            format_refresh_rate(f32::INFINITY)
        );
    }

    #[test]
    fn absurd_values_return_to_java() {
        assert_eq!(None, format_refresh_rate(2.0e9));
    }
}
