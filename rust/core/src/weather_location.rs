//! Weather location rules: coordinate validation, the mainland language split, administrative
//! suffix stripping, the 10 km same-area check, the ipip.net place parse and the Open-Meteo
//! candidate scoring. JSON decoding is shared with the Java Gson layer.

use serde_json::Value;

pub const CHINESE_COUNTRIES: [&str; 4] = ["CN", "HK", "MO", "TW"];
const SUFFIXES: [&str; 10] = [
    "维吾尔自治区",
    "壮族自治区",
    "回族自治区",
    "自治区",
    "自治州",
    "特别行政区",
    "地区",
    "省",
    "市",
    "盟",
];
const SAME_AREA_KM: f64 = 10.0;

pub fn valid_coordinates(latitude: f64, longitude: f64) -> bool {
    latitude.is_finite()
        && longitude.is_finite()
        && latitude.abs() <= 90.0
        && longitude.abs() <= 180.0
}

pub fn chinese(country: &str) -> bool {
    let upper = country.to_ascii_uppercase();
    CHINESE_COUNTRIES.contains(&upper.as_str())
}

pub fn language(country: &str) -> &'static str {
    if chinese(country) {
        "zh-CN"
    } else {
        "en"
    }
}

/// 广东省 / 北京市 / 延边朝鲜族自治州 compare as 广东 / 北京 / 延边朝鲜族.
pub fn bare(name: &str) -> String {
    let value = name.trim();
    for suffix in SUFFIXES {
        if value.len() > suffix.len() && value.ends_with(suffix) {
            return value[..value.len() - suffix.len()].to_string();
        }
    }
    value.to_string()
}

pub fn display_city(city: &str, country: &str, has_han: bool) -> String {
    if chinese(country) && !has_han {
        return "当前位置".to_string();
    }
    if city.is_empty() {
        if country.is_empty() || chinese(country) {
            "当前位置".to_string()
        } else {
            "Current location".to_string()
        }
    } else {
        city.to_string()
    }
}

/// Great-circle distance under 10 km.
pub fn same_area(latitude: f64, longitude: f64, lat: f64, lon: f64) -> bool {
    if !lat.is_finite() || !lon.is_finite() {
        return false;
    }
    let a = (latitude - lat).to_radians();
    let b = (longitude - lon).to_radians();
    let h = (a / 2.0).sin().powi(2)
        + lat.to_radians().cos() * latitude.to_radians().cos() * (b / 2.0).sin().powi(2);
    6371.0 * 2.0 * h.min(1.0).sqrt().asin() < SAME_AREA_KM
}

/// `["province","city"]` for a mainland ipip.net answer, empty otherwise.
pub fn ipip(data: &Value) -> String {
    let Some(object) = data.as_object() else {
        return String::new();
    };
    if text(data, "ret") != "ok" {
        return String::new();
    }
    let Some(location) = object
        .get("data")
        .and_then(|body| body.get("location"))
        .and_then(Value::as_array)
    else {
        return String::new();
    };
    let part = |index: usize| {
        location
            .get(index)
            .and_then(Value::as_str)
            .map(str::trim)
            .unwrap_or("")
            .to_string()
    };
    let country = part(0);
    let province = part(1);
    let city = part(2);
    if country != "中国"
        || province.is_empty()
        || matches!(province.as_str(), "香港" | "澳门" | "台湾")
    {
        return String::new();
    }
    format!(
        "[{}]",
        [province, city]
            .iter()
            .map(|value| serde_json::to_string(value).unwrap_or_default())
            .collect::<Vec<_>>()
            .join(",")
    )
}

/// `lat,lon` of the Open-Meteo geocoding row that matches the place, empty when none does.
pub fn pick(data: &Value, province: &str, city: &str) -> String {
    let Some(results) = data.get("results").and_then(Value::as_array) else {
        return String::new();
    };
    let province = bare(province);
    let city = bare(city);
    let mut best: Option<(&Value, i32, i64)> = None;
    for row in results {
        if !row.is_object() || !text(row, "country_code").eq_ignore_ascii_case("CN") {
            continue;
        }
        let (Some(_latitude), Some(_longitude)) =
            (number(row, "latitude"), number(row, "longitude"))
        else {
            continue;
        };
        if bare(&text(row, "admin1")) != province {
            continue;
        }
        let name = bare(&text(row, "name"));
        let feature = text(row, "feature_code");
        let capital = feature.starts_with("PPLA") || feature == "PPLC";
        let mut score = 1;
        if !city.is_empty() && (name == city || bare(&text(row, "admin2")) == city) {
            score += 4;
        }
        if capital {
            score += 2;
        }
        if city.is_empty() && !capital {
            continue;
        }
        let population = population(row);
        let better = match best {
            None => true,
            Some((_, best_score, best_population)) => {
                score > best_score || (score == best_score && population > best_population)
            }
        };
        if better {
            best = Some((row, score, population));
        }
    }
    let Some((row, score, _)) = best else {
        return String::new();
    };
    if !city.is_empty() && score < 5 {
        return String::new();
    }
    let (Some(latitude), Some(longitude)) = (number(row, "latitude"), number(row, "longitude"))
    else {
        return String::new();
    };
    format!("{},{}", latitude, longitude)
}

fn text(value: &Value, key: &str) -> String {
    let Some(item) = value.get(key) else {
        return String::new();
    };
    match item {
        Value::String(text) => text.trim().to_string(),
        Value::Number(number) => number.to_string(),
        Value::Bool(flag) => flag.to_string(),
        _ => String::new(),
    }
}

fn number(value: &Value, key: &str) -> Option<f64> {
    value
        .get(key)
        .and_then(Value::as_f64)
        .filter(|value| value.is_finite())
}

fn population(row: &Value) -> i64 {
    match row.get("population") {
        Some(Value::Number(number)) => number
            .as_i64()
            .or_else(|| number.as_f64().map(|value| value as i64))
            .unwrap_or(0),
        _ => 0,
    }
}

/// Better a strict match than a wrong city: a by-city lookup needs the name or admin2, a
/// by-province lookup takes the capital.
pub fn accepts_city_match(score: i32, city_empty: bool) -> bool {
    city_empty || score >= 5
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn coordinates_must_be_finite_and_in_range() {
        assert!(valid_coordinates(39.9, 116.4));
        assert!(valid_coordinates(-90.0, 180.0));
        assert!(!valid_coordinates(90.1, 0.0));
        assert!(!valid_coordinates(0.0, 180.1));
        assert!(!valid_coordinates(f64::NAN, 0.0));
        assert!(!valid_coordinates(0.0, f64::INFINITY));
    }

    #[test]
    fn language_follows_the_country_not_the_ui() {
        for country in ["CN", "cn", "HK", "MO", "TW"] {
            assert!(chinese(country), "{country}");
            assert_eq!(language(country), "zh-CN", "{country}");
        }
        for country in ["US", "", "JP"] {
            assert!(!chinese(country), "{country}");
            assert_eq!(language(country), "en", "{country}");
        }
    }

    #[test]
    fn administrative_suffixes_are_stripped_in_order() {
        assert_eq!(bare("广东省"), "广东");
        assert_eq!(bare("北京市"), "北京");
        assert_eq!(bare("延边朝鲜族自治州"), "延边朝鲜族");
        assert_eq!(bare("内蒙古自治区"), "内蒙古");
        assert_eq!(bare("新疆维吾尔自治区"), "新疆");
        assert_eq!(bare("香港特别行政区"), "香港");
        assert_eq!(bare("阿里地区"), "阿里");
        assert_eq!(bare("兴安盟"), "兴安");
        assert_eq!(bare("省"), "省");
        assert_eq!(bare(" 广东 "), "广东");
    }

    #[test]
    fn the_display_city_falls_back_for_foreign_or_unreadable_names() {
        assert_eq!(display_city("北京", "CN", true), "北京");
        assert_eq!(display_city("Beijing", "CN", false), "当前位置");
        assert_eq!(display_city("", "CN", false), "当前位置");
        assert_eq!(display_city("", "", false), "当前位置");
        assert_eq!(display_city("", "US", false), "Current location");
        assert_eq!(display_city("San Francisco", "US", false), "San Francisco");
    }

    #[test]
    fn the_same_area_is_ten_kilometres() {
        assert!(same_area(39.9042, 116.4074, 39.9500, 116.4500));
        assert!(!same_area(39.9042, 116.4074, 39.0842, 117.2009));
        assert!(!same_area(39.9042, 116.4074, f64::NAN, 116.0));
        assert!(!same_area(39.9042, 116.4074, 39.0, f64::INFINITY));
    }

    #[test]
    fn ipip_accepts_only_the_mainland() {
        let data = json!({"ret": "ok", "data": {"location": ["中国", "广东省", "广州市"]}});
        assert_eq!(ipip(&data), r#"["广东省","广州市"]"#);
        let hk = json!({"ret": "ok", "data": {"location": ["中国", "香港", ""]}});
        assert_eq!(ipip(&hk), "");
        let us = json!({"ret": "ok", "data": {"location": ["美国", "加州", "洛杉矶"]}});
        assert_eq!(ipip(&us), "");
        let down = json!({"ret": "fail"});
        assert_eq!(ipip(&down), "");
        assert_eq!(ipip(&json!(null)), "");
    }

    fn geocoding() -> Value {
        json!({"results": [
            {"name": "Shenzhen", "admin1": "广东省", "admin2": "深圳市", "country_code": "CN",
             "feature_code": "PPLA2", "latitude": 22.5455, "longitude": 114.0683, "population": 17494398},
            {"name": "广州", "admin1": "广东省", "admin2": "广州市", "country_code": "CN",
             "feature_code": "PPLA", "latitude": 23.1167, "longitude": 113.25, "population": 11000000},
            {"name": "Zhongshan", "admin1": "广东省", "admin2": "中山市", "country_code": "CN",
             "feature_code": "PPLA2", "latitude": 22.5167, "longitude": 113.3833, "population": 3800000},
            {"name": "Guangzhou", "admin1": "广东省", "admin2": "广州市", "country_code": "CN",
             "feature_code": "PPL", "latitude": 23.0, "longitude": 113.0, "population": 100},
            {"name": "Los Angeles", "admin1": "California", "country_code": "US",
             "feature_code": "PPLA", "latitude": 34.05, "longitude": -118.24, "population": 3800000}
        ]})
    }

    #[test]
    fn a_city_lookup_needs_the_name_or_its_admin2() {
        assert_eq!(pick(&geocoding(), "广东省", "广州市"), "23.1167,113.25");
        assert_eq!(pick(&geocoding(), "广东省", "中山市"), "22.5167,113.3833");
        // No row carries that city: the province row alone is not enough.
        assert_eq!(pick(&geocoding(), "广东省", "珠海市"), "");
    }

    #[test]
    fn a_province_lookup_takes_the_most_populated_capital() {
        assert_eq!(pick(&geocoding(), "广东省", ""), "22.5455,114.0683");
        assert_eq!(pick(&geocoding(), "北京市", ""), "");
        assert_eq!(pick(&json!({"results": []}), "广东省", ""), "");
        assert_eq!(pick(&json!({"results": "no"}), "广东省", ""), "");
    }

    #[test]
    fn a_city_match_rule_is_explicit() {
        assert!(accepts_city_match(4, true));
        assert!(accepts_city_match(5, false));
        assert!(!accepts_city_match(4, false));
    }
}
