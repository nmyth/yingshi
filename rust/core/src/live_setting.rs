//! Scalar `LiveParser.Setting` lines plus header maps: UA, referer/origin, parse/click, format,
//! forceKey, JSON headers, cookie and KODIPROP header parameters. The key/DRM state stays in Java
//! because it owns `ClearKey` and `Drm`.

use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct Update {
    #[serde(skip_serializing_if = "Option::is_none")]
    ua: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    referer: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    origin: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    parse: Option<Option<i32>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    click: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    format: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    force_key: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    header: Option<BTreeMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    headers: Option<BTreeMap<String, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    drm_scheme: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    drm_license: Option<String>,
}

fn find_ci(haystack: &str, needle: &str) -> Option<usize> {
    let haystack = haystack.as_bytes();
    let needle = needle.as_bytes();
    if needle.is_empty() {
        return Some(0);
    }
    haystack
        .windows(needle.len())
        .position(|window| window.eq_ignore_ascii_case(needle))
}

fn split_value(
    line: &str,
    delimiter: &str,
    case_insensitive: bool,
    strip_quotes: bool,
) -> Option<String> {
    let start = if case_insensitive {
        find_ci(line, delimiter)?
    } else {
        line.find(delimiter)?
    };
    let rest = &line[start + delimiter.len()..];
    if rest.is_empty() {
        return None;
    }
    let end = if case_insensitive {
        find_ci(rest, delimiter)
    } else {
        rest.find(delimiter)
    }
    .unwrap_or(rest.len());
    let value = rest[..end].trim();
    Some(if strip_quotes {
        value.replace('"', "")
    } else {
        value.to_string()
    })
}

fn ua(line: &str) -> Option<String> {
    let mut value = None;
    if find_ci(line, "user-agent=").is_some() {
        value = split_value(line, "user-agent=", true, true);
    }
    if line.contains("ua=") {
        value = split_value(line, "ua=", false, true);
    }
    value
}

fn format(line: &str) -> Option<Option<String>> {
    let mut value: Option<String> = None;
    let mut touched = false;
    if line.starts_with("format=") {
        touched = true;
        let Some(part) = split_value(line, "format=", false, false) else {
            return Some(None);
        };
        value = Some(part);
    }
    if line.contains("manifest_type=") {
        touched = true;
        let Some(part) = split_value(line, "manifest_type=", false, false) else {
            return Some(None);
        };
        value = Some(part);
    }
    if !touched {
        return None;
    }
    Some(value.map(|part| match part.as_str() {
        "mpd" | "dash" => "mpd".to_string(),
        "hls" => "hls".to_string(),
        _ => part,
    }))
}

fn json_map(text: &str) -> Option<BTreeMap<String, String>> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    let serde_json::Value::Object(object) = value else {
        return None;
    };
    Some(
        object
            .into_iter()
            .map(|(key, value)| {
                let value = match value {
                    serde_json::Value::String(text) => text.trim().to_string(),
                    serde_json::Value::Bool(flag) => flag.to_string(),
                    serde_json::Value::Number(number) => number.to_string(),
                    _ => String::new(),
                };
                (key, value)
            })
            .collect(),
    )
}

fn header_values(line: &str) -> Option<BTreeMap<String, String>> {
    let mut values = BTreeMap::new();
    let mut touched = false;
    let header_at = line
        .match_indices("header=")
        .map(|(start, _)| start)
        .find(|start| *start == 0 || line[..*start].ends_with(char::is_whitespace));
    if let Some(start) = line.find("#EXTHTTP:") {
        touched = true;
        let start = start + "#EXTHTTP:".len();
        let end = header_at.filter(|at| *at >= start).unwrap_or(line.len());
        values.extend(json_map(line[start..end].trim())?);
    }
    if let Some(start) = header_at {
        touched = true;
        if let Some(map) = json_map(line[start + "header=".len()..].trim()) {
            values.extend(map);
        }
    }
    touched.then_some(values)
}

fn cookie_header(line: &str) -> Option<BTreeMap<String, String>> {
    let value = split_value(line, "cookie=", true, true)?;
    Some(BTreeMap::from([("Cookie".to_string(), value)]))
}

fn collect_header_params<'a>(
    params: impl IntoIterator<Item = &'a str>,
    values: &mut BTreeMap<String, String>,
    drm_scheme: &mut Option<String>,
    drm_license: &mut Option<String>,
) {
    for param in params {
        let Some((key, value)) = param.split_once('=') else {
            continue;
        };
        let key = key.trim().replace('"', "");
        let value = value.trim().replace('"', "");
        match key.as_str() {
            "drmScheme" => *drm_scheme = Some(value),
            "drmLicense" => *drm_license = Some(value),
            _ => {
                values.insert(key, value);
            }
        }
    }
}

fn header_params(line: &str) -> (BTreeMap<String, String>, Option<String>, Option<String>) {
    let mut values = BTreeMap::new();
    let mut drm_scheme = None;
    let mut drm_license = None;
    if let Some(start) = line.find("headers=") {
        collect_header_params(
            line[start + "headers=".len()..].trim().split('&'),
            &mut values,
            &mut drm_scheme,
            &mut drm_license,
        );
    } else if line.contains('|') {
        for text in line.split('|') {
            collect_header_params(
                text.trim().split('&'),
                &mut values,
                &mut drm_scheme,
                &mut drm_license,
            );
        }
    } else {
        collect_header_params(
            line.trim().split('&'),
            &mut values,
            &mut drm_scheme,
            &mut drm_license,
        );
    }
    (values, drm_scheme, drm_license)
}

fn parse(line: &str) -> Option<Update> {
    if line.starts_with("ua") {
        return Some(Update {
            ua: Some(ua(line)),
            ..Update::default()
        });
    }
    if line.starts_with("parse") {
        return Some(Update {
            parse: Some(
                split_value(line, "parse=", false, false).and_then(|value| value.parse().ok()),
            ),
            ..Update::default()
        });
    }
    if line.starts_with("click") {
        return Some(Update {
            click: Some(split_value(line, "click=", false, false)),
            ..Update::default()
        });
    }
    if line.starts_with("format")
        || line.starts_with("#KODIPROP:inputstream.adaptive.manifest_type")
    {
        return Some(Update {
            format: format(line),
            ..Update::default()
        });
    }
    if line.starts_with("origin") {
        return Some(Update {
            origin: Some(split_value(line, "origin=", true, true)),
            ..Update::default()
        });
    }
    if line.starts_with("referer") {
        return Some(Update {
            referer: Some(split_value(line, "referer=", true, true)),
            ..Update::default()
        });
    }
    if line.starts_with("forceKey") {
        return Some(Update {
            force_key: split_value(line, "forceKey=", false, false)
                .map(|value| value.eq_ignore_ascii_case("true")),
            ..Update::default()
        });
    }
    if line.starts_with("header=") || line.starts_with("#EXTHTTP:") {
        return Some(Update {
            header: header_values(line),
            ..Update::default()
        });
    }
    if line.starts_with("#EXTVLCOPT:http-cookie") {
        return Some(Update {
            header: cookie_header(line),
            ..Update::default()
        });
    }
    if line.starts_with("#KODIPROP:inputstream.adaptive.stream_headers")
        || line.starts_with("#KODIPROP:inputstream.adaptive.common_headers")
    {
        let (headers, drm_scheme, drm_license) = header_params(line);
        return Some(Update {
            headers: Some(headers),
            drm_scheme,
            drm_license,
            ..Update::default()
        });
    }
    if line.starts_with("#EXTVLCOPT:http-user-agent") {
        return Some(Update {
            ua: Some(ua(line)),
            ..Update::default()
        });
    }
    if line.starts_with("#EXTVLCOPT:http-origin") {
        return Some(Update {
            origin: Some(split_value(line, "origin=", true, true)),
            ..Update::default()
        });
    }
    if line.starts_with("#EXTVLCOPT:http-referrer") {
        return Some(Update {
            referer: Some(split_value(line, "referrer=", true, true)),
            ..Update::default()
        });
    }
    None
}

pub fn setting_json(line: &str) -> Option<String> {
    serde_json::to_string(&parse(line)?).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn update(line: &str) -> serde_json::Value {
        serde_json::from_str(&setting_json(line).unwrap()).unwrap()
    }

    #[test]
    fn ua_values_are_trimmed_and_unquoted() {
        assert_eq!(serde_json::json!({"ua": "VLC/3.0"}), update("ua= VLC/3.0 "));
        assert_eq!(
            serde_json::json!({"ua": "VLC/3.0"}),
            update("#EXTVLCOPT:http-user-agent=\"VLC/3.0\"")
        );
        assert_eq!(
            serde_json::json!({"ua": "Agent"}),
            update("#EXTVLCOPT:http-user-agent=Agent")
        );
        assert_eq!(serde_json::json!({"ua": null}), update("ua="));
    }

    #[test]
    fn referer_and_origin_are_case_insensitive_split() {
        assert_eq!(
            serde_json::json!({"referer": "https://a/"}),
            update("referer=\"https://a/\"")
        );
        assert_eq!(
            serde_json::json!({"referer": "https://b/"}),
            update("#EXTVLCOPT:http-referrer=https://b/")
        );
        assert_eq!(
            serde_json::json!({"origin": "https://c/"}),
            update("#EXTVLCOPT:http-origin=https://c/")
        );
    }

    #[test]
    fn parse_click_and_force_key_keep_java_semantics() {
        assert_eq!(serde_json::json!({"parse": 1}), update("parse= 1 "));
        assert_eq!(serde_json::json!({"parse": null}), update("parse=x"));
        assert_eq!(serde_json::json!({"parse": null}), update("parse="));
        assert_eq!(
            serde_json::json!({"click": "\"x\""}),
            update("click= \"x\" ")
        );
        assert_eq!(
            serde_json::json!({"forceKey": true}),
            update("forceKey=TRUE")
        );
        assert_eq!(
            serde_json::json!({"forceKey": false}),
            update("forceKey=no")
        );
        assert_eq!(serde_json::json!({}), update("forceKey="));
    }

    #[test]
    fn format_maps_mpd_dash_and_hls() {
        assert_eq!(serde_json::json!({"format": "mpd"}), update("format=dash"));
        assert_eq!(serde_json::json!({"format": "mpd"}), update("format=mpd"));
        assert_eq!(serde_json::json!({"format": "hls"}), update("format=hls"));
        assert_eq!(
            serde_json::json!({"format": "mpd"}),
            update("#KODIPROP:inputstream.adaptive.manifest_type=mpd")
        );
        assert_eq!(serde_json::json!({"format": null}), update("format="));
    }

    #[test]
    fn header_json_becomes_a_string_map() {
        assert_eq!(
            serde_json::json!({"header": {"A": "B", "N": "x"}}),
            update("header={\"A\":\"B\",\"N\":\"  x  \"}")
        );
        assert_eq!(
            serde_json::json!({"header": {"C": "1", "D": "true", "E": ""}}),
            update("#EXTHTTP:{\"C\":1,\"D\":true,\"E\":{\"F\":\"G\"}}")
        );
    }

    #[test]
    fn both_header_forms_merge_and_bad_json_makes_no_update() {
        assert_eq!(
            serde_json::json!({"header": {"A": "B", "C": "D"}}),
            update("#EXTHTTP:{\"A\":\"B\"} header={\"C\":\"D\"}")
        );
        assert_eq!(serde_json::json!({"header": {}}), update("header={bad"));
        assert_eq!(serde_json::json!({}), update("#EXTHTTP:{bad"));
        assert!(setting_json("headers=A=B").is_none());
    }

    #[test]
    fn cookie_and_kodiprop_params_become_updates() {
        assert_eq!(
            serde_json::json!({"header": {"Cookie": "a=b"}}),
            update("#EXTVLCOPT:http-cookie=\"a=b\"")
        );
        assert_eq!(
            serde_json::json!({"headers": {"User-Agent": "foo", "Cookie": "bar", "X": "y"}}),
            update(
                "#KODIPROP:inputstream.adaptive.stream_headers=User-Agent=foo&Cookie= bar &X=\"y\""
            )
        );
        assert_eq!(
            serde_json::json!({"headers": {"A": "B|C=D"}}),
            update("#KODIPROP:inputstream.adaptive.common_headers=A=B|C=D")
        );
    }

    #[test]
    fn kodiprop_drm_parameters_stay_separate_from_headers() {
        assert_eq!(
            serde_json::json!({
                "headers": {"A": "B"},
                "drmScheme": "com.widevine.alpha",
                "drmLicense": "https://x"
            }),
            update(
                "#KODIPROP:inputstream.adaptive.common_headers=drmScheme=com.widevine.alpha&drmLicense=https://x&A=B"
            )
        );
        assert_eq!(
            serde_json::json!({"headers": {"A": "B", "C": "D"}}),
            update("#KODIPROP:inputstream.adaptive.stream_headers|A=B&C=D")
        );
    }

    #[test]
    fn other_setting_lines_stay_in_java() {
        assert!(setting_json("#KODIPROP:inputstream.adaptive.license_key=https://a").is_none());
    }
}
