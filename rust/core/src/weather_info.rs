//! Weather condition mapping: WMO families/descriptions, World Weather Online codes, the low
//! precision solar position and the wttr.in backup reading. Network requests and the weather
//! request object stay on Android.

use serde_json::Value;

pub const KIND_CLEAR: i32 = 0;
pub const KIND_PARTLY_CLOUDY: i32 = 1;
pub const KIND_CLOUDY: i32 = 2;
pub const KIND_FOG: i32 = 3;
pub const KIND_RAIN: i32 = 4;
pub const KIND_SLEET: i32 = 5;
pub const KIND_SNOW: i32 = 6;
pub const KIND_THUNDER: i32 = 7;
pub const KIND_UNKNOWN: i32 = 8;

pub fn kind(code: i32) -> i32 {
    match code {
        0 => KIND_CLEAR,
        1 | 2 => KIND_PARTLY_CLOUDY,
        3 => KIND_CLOUDY,
        45 | 48 => KIND_FOG,
        51 | 53 | 55 | 61 | 63 | 65 | 80 | 81 | 82 => KIND_RAIN,
        56 | 57 | 66 | 67 => KIND_SLEET,
        71 | 73 | 75 | 77 | 85 | 86 => KIND_SNOW,
        95 | 96 | 99 => KIND_THUNDER,
        _ => KIND_UNKNOWN,
    }
}

pub fn describe(code: i32) -> &'static str {
    match code {
        0 => "晴",
        1 | 2 => "多云",
        3 => "阴",
        45 | 48 => "雾",
        51 | 53 | 55 => "毛毛雨",
        56 | 57 | 66 | 67 => "冻雨",
        61 | 63 | 65 => "雨",
        71 | 73 | 75 | 77 => "雪",
        80 | 81 | 82 => "阵雨",
        85 | 86 => "阵雪",
        95 | 96 | 99 => "雷雨",
        _ => "天气未知",
    }
}

/// World Weather Online condition codes (wttr.in) as the WMO codes the icon and description know.
pub fn from_wwo(code: i32) -> i32 {
    match code {
        113 => 0,
        116 => 2,
        119 | 122 => 3,
        143 | 248 => 45,
        260 => 48,
        263 | 266 => 51,
        185 | 281 => 56,
        284 => 57,
        293 | 296 => 61,
        299 | 302 => 63,
        305 | 308 => 65,
        182 | 311 | 317 | 362 => 66,
        314 | 320 | 365 => 67,
        323 | 326 => 71,
        227 | 329 | 332 => 73,
        230 | 335 | 338 => 75,
        350 | 374 | 377 => 77,
        176 | 353 => 80,
        356 => 81,
        359 => 82,
        179 | 368 => 85,
        371 => 86,
        200 | 386 | 389 | 392 | 395 => 95,
        _ => -1,
    }
}

/// Whether the sun is up at a place (the backup forecast does not say). Low-precision solar
/// position, good to a few minutes around sunrise and sunset.
pub fn daylight(latitude: f64, longitude: f64, utc_millis: i64) -> bool {
    let days = utc_millis as f64 / 86_400_000.0 + 2_440_587.5 - 2_451_545.0;
    let mean = normal(357.528 + 0.9856003 * days).to_radians();
    let ecliptic =
        (normal(280.460 + 0.9856474 * days) + 1.915 * mean.sin() + 0.020 * (2.0 * mean).sin())
            .to_radians();
    let tilt = (23.439 - 0.0000004 * days).to_radians();
    let declination = (tilt.sin() * ecliptic.sin()).asin();
    let ascension = (tilt.cos() * ecliptic.sin()).atan2(ecliptic.cos());
    let sidereal =
        normal((18.697374558 + 24.06570982441908 * days) * 15.0 + longitude).to_radians();
    let hour = sidereal - ascension;
    let lat = latitude.to_radians();
    let elevation =
        (lat.sin() * declination.sin() + lat.cos() * declination.cos() * hour.cos()).asin();
    elevation.to_degrees() > -0.833
}

fn normal(degrees: f64) -> f64 {
    let value = degrees % 360.0;
    if value < 0.0 {
        value + 360.0
    } else {
        value
    }
}

/// `temp,code` from a wttr.in `?format=j1` answer; empty when the temperature is not believable.
pub fn wttr(json: &str) -> String {
    let Ok(data) = serde_json::from_str::<Value>(json) else {
        return String::new();
    };
    let Some(now) = data
        .get("current_condition")
        .and_then(Value::as_array)
        .and_then(|list| list.first())
    else {
        return String::new();
    };
    let Some(temperature) = now.get("temp_C").and_then(Value::as_str) else {
        return String::new();
    };
    let Ok(temperature) = temperature.trim().parse::<f64>() else {
        return String::new();
    };
    if !temperature.is_finite() || temperature < -90.0 || temperature > 60.0 {
        return String::new();
    }
    let code = now
        .get("weatherCode")
        .and_then(Value::as_str)
        .and_then(|value| value.trim().parse::<i32>().ok())
        .map(from_wwo)
        .unwrap_or(-1);
    format!("{},{}", temperature, code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weather_families_are_stable() {
        assert_eq!(kind(0), KIND_CLEAR);
        for code in [1, 2] {
            assert_eq!(kind(code), KIND_PARTLY_CLOUDY, "{code}");
        }
        assert_eq!(kind(3), KIND_CLOUDY);
        for code in [45, 48] {
            assert_eq!(kind(code), KIND_FOG, "{code}");
        }
        for code in [51, 53, 55, 61, 63, 65, 80, 81, 82] {
            assert_eq!(kind(code), KIND_RAIN, "{code}");
        }
        for code in [56, 57, 66, 67] {
            assert_eq!(kind(code), KIND_SLEET, "{code}");
        }
        for code in [71, 73, 75, 77, 85, 86] {
            assert_eq!(kind(code), KIND_SNOW, "{code}");
        }
        for code in [95, 96, 99] {
            assert_eq!(kind(code), KIND_THUNDER, "{code}");
        }
        assert_eq!(kind(-1), KIND_UNKNOWN);
        assert_eq!(kind(100), KIND_UNKNOWN);
    }

    #[test]
    fn descriptions_follow_the_family() {
        assert_eq!(describe(0), "晴");
        assert_eq!(describe(2), "多云");
        assert_eq!(describe(3), "阴");
        assert_eq!(describe(51), "毛毛雨");
        assert_eq!(describe(66), "冻雨");
        assert_eq!(describe(82), "阵雨");
        assert_eq!(describe(86), "阵雪");
        assert_eq!(describe(99), "雷雨");
        assert_eq!(describe(100), "天气未知");
    }

    #[test]
    fn backup_codes_fall_in_the_same_families() {
        assert_eq!(kind(from_wwo(113)), KIND_CLEAR);
        assert_eq!(kind(from_wwo(116)), KIND_PARTLY_CLOUDY);
        for code in [119, 122] {
            assert_eq!(kind(from_wwo(code)), KIND_CLOUDY, "{code}");
        }
        for code in [143, 248, 260] {
            assert_eq!(kind(from_wwo(code)), KIND_FOG, "{code}");
        }
        for code in [176, 263, 266, 293, 296, 299, 302, 305, 308, 353, 356, 359] {
            assert_eq!(kind(from_wwo(code)), KIND_RAIN, "{code}");
        }
        for code in [182, 185, 281, 284, 311, 314, 317, 320, 362, 365] {
            assert_eq!(kind(from_wwo(code)), KIND_SLEET, "{code}");
        }
        for code in [
            179, 227, 230, 323, 326, 329, 332, 335, 338, 350, 368, 371, 374, 377,
        ] {
            assert_eq!(kind(from_wwo(code)), KIND_SNOW, "{code}");
        }
        for code in [200, 386, 389, 392, 395] {
            assert_eq!(kind(from_wwo(code)), KIND_THUNDER, "{code}");
        }
        assert_eq!(kind(from_wwo(0)), KIND_UNKNOWN);
    }

    #[test]
    fn daylight_follows_the_sun_at_the_place() {
        // Beijing 2026-11-15: sunrise 06:59, sunset 16:59 local (UTC+8).
        assert!(!daylight(39.9, 116.4, 1_794_696_000_000));
        assert!(daylight(39.9, 116.4, 1_794_698_400_000));
        // Urumqi keeps Beijing time but its sun is two hours later.
        assert!(!daylight(43.8, 87.6, 1_794_702_600_000));
        assert!(daylight(43.8, 87.6, 1_794_738_600_000));
        // Sydney in June.
        assert!(!daylight(-33.87, 151.21, 1_781_987_400_000));
        assert!(daylight(-33.87, 151.21, 1_782_007_200_000));
    }

    #[test]
    fn a_backup_forecast_keeps_only_a_believable_reading() {
        assert_eq!(
            wttr(r#"{"current_condition":[{"temp_C":"12","weatherCode":"122"}]}"#),
            "12,3"
        );
        assert_eq!(
            wttr(r#"{"current_condition":[{"temp_C":"-5","weatherCode":"338"}]}"#),
            "-5,75"
        );
        assert_eq!(
            wttr(r#"{"current_condition":[{"temp_C":"21","weatherCode":"999"}]}"#),
            "21,-1"
        );
        assert_eq!(wttr(r#"{"current_condition":[{"temp_C":"21"}]}"#), "21,-1");
        for invalid in [
            "{}",
            r#"{"current_condition":[]}"#,
            r#"{"current_condition":[{"weatherCode":"113"}]}"#,
            r#"{"current_condition":[{"temp_C":"","weatherCode":"113"}]}"#,
            r#"{"current_condition":[{"temp_C":"NaN"}]}"#,
            r#"{"current_condition":[{"temp_C":"999"}]}"#,
            "not json",
        ] {
            assert_eq!(wttr(invalid), "", "{invalid}");
        }
    }
}
