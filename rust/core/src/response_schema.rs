//! Provider response checks: whether a message means success, whether an `error` field is real,
//! and which player-URL shapes the adapter may accept. JSON parsing and the HTTP layer stay on
//! Android; this module only judges the decoded value.

use serde::Serialize;
use serde_json::{json, Value};

pub fn success_message(message: &str) -> bool {
    message.eq_ignore_ascii_case("ok")
        || message.eq_ignore_ascii_case("success")
        || matches!(message, "成功" | "请求成功" | "获取成功" | "数据返回成功")
}

pub fn is_error(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Array(_) | Value::Object(_) => true,
        Value::String(text) => {
            let text = text.trim();
            !text.is_empty() && text != "0" && !text.eq_ignore_ascii_case("false")
        }
        Value::Bool(flag) => *flag,
        Value::Number(number) => {
            let text = number.to_string();
            text != "0"
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlayableUrl {
    pub playable: bool,
    pub url: Value,
}

fn text(value: &Value) -> String {
    match value {
        Value::String(text) => text.trim().to_string(),
        Value::Bool(flag) => flag.to_string(),
        Value::Number(number) => number.to_string(),
        _ => String::new(),
    }
}

fn empty_string(value: &Value) -> bool {
    value
        .as_str()
        .map(|text| text.trim().is_empty())
        .unwrap_or(false)
}

pub fn playable_url(url: &Value) -> Result<PlayableUrl, &'static str> {
    match url {
        Value::Null => Err("Player URL unavailable"),
        Value::String(_) => Ok(PlayableUrl {
            playable: !text(url).is_empty(),
            url: url.clone(),
        }),
        Value::Array(values) => {
            if values.len() % 2 != 0 {
                return Err("Invalid player URL pairs");
            }
            let mut playable = false;
            for (index, value) in values.iter().enumerate() {
                if !value.is_string() {
                    return Err("Invalid player URL pair");
                }
                if index % 2 == 1 && !text(value).is_empty() {
                    playable = true;
                }
            }
            let mut cleaned = values.clone();
            let mut index = cleaned.len();
            while index >= 2 {
                index -= 2;
                if empty_string(&cleaned[index + 1]) {
                    cleaned.remove(index + 1);
                    cleaned.remove(index);
                }
            }
            Ok(PlayableUrl {
                playable,
                url: Value::Array(cleaned),
            })
        }
        Value::Object(object) => {
            let values = object
                .get("values")
                .and_then(Value::as_array)
                .ok_or("Invalid player URL object")?;
            let mut playable = false;
            for item in values {
                let value = item
                    .as_object()
                    .and_then(|row| row.get("v"))
                    .and_then(Value::as_str)
                    .ok_or("Invalid player URL value")?;
                if !value.trim().is_empty() {
                    playable = true;
                }
            }
            let cleaned: Vec<Value> = values
                .iter()
                .filter(|item| {
                    item.as_object()
                        .and_then(|row| row.get("v"))
                        .and_then(Value::as_str)
                        .map(|value| !value.trim().is_empty())
                        .unwrap_or(false)
                })
                .cloned()
                .collect();
            let mut object = object.clone();
            object.insert("position".to_string(), json!(0));
            object.insert("values".to_string(), Value::Array(cleaned));
            Ok(PlayableUrl {
                playable,
                url: Value::Object(object),
            })
        }
        _ => Err("Invalid player URL schema"),
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PlayableOutput<'a> {
    ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    playable: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    url: Option<&'a Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<&'a str>,
}

pub fn playable_url_json(input: &str) -> String {
    let url = match serde_json::from_str::<Value>(input) {
        Ok(url) => url,
        Err(_) => {
            return serde_json::to_string(&PlayableOutput {
                ok: false,
                playable: None,
                url: None,
                error: Some("Invalid player URL schema"),
            })
            .unwrap_or_default()
        }
    };
    match playable_url(&url) {
        Ok(result) => serde_json::to_string(&PlayableOutput {
            ok: true,
            playable: Some(result.playable),
            url: Some(&result.url),
            error: None,
        })
        .unwrap_or_default(),
        Err(error) => serde_json::to_string(&PlayableOutput {
            ok: false,
            playable: None,
            url: None,
            error: Some(error),
        })
        .unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn success_messages_are_the_fixed_set() {
        assert!(success_message("ok"));
        assert!(success_message("OK"));
        assert!(success_message("Success"));
        assert!(success_message("成功"));
        assert!(success_message("请求成功"));
        assert!(success_message("获取成功"));
        assert!(success_message("数据返回成功"));
        assert!(!success_message("分享已失效"));
        assert!(!success_message(""));
        assert!(!success_message("okay"));
    }

    #[test]
    fn only_a_filled_error_field_is_an_error() {
        assert!(!is_error(&Value::Null));
        assert!(!is_error(&json!("")));
        assert!(!is_error(&json!("  ")));
        assert!(!is_error(&json!("0")));
        assert!(!is_error(&json!("false")));
        assert!(!is_error(&json!("FALSE")));
        assert!(!is_error(&json!(0)));
        assert!(!is_error(&json!(false)));
        assert!(is_error(&json!("1")));
        assert!(is_error(&json!("true")));
        assert!(is_error(&json!("captcha")));
        assert!(is_error(&json!(1)));
        assert!(is_error(&json!(true)));
        assert!(is_error(&json!({})));
        assert!(is_error(&json!([])));
    }

    #[test]
    fn plain_strings_and_empty_strings_are_valid_url_shapes() {
        assert_eq!(
            PlayableUrl {
                playable: true,
                url: json!("https://example.test/v")
            },
            playable_url(&json!("https://example.test/v")).unwrap()
        );
        assert_eq!(
            PlayableUrl {
                playable: false,
                url: json!("")
            },
            playable_url(&json!("")).unwrap()
        );
    }

    #[test]
    fn quality_pairs_keep_the_last_playable_entries() {
        let result = playable_url(&json!(["bad", "", "good", "https://example.test/v"])).unwrap();
        assert!(result.playable);
        assert_eq!(json!(["good", "https://example.test/v"]), result.url);
        assert!(playable_url(&json!([]))
            .unwrap()
            .url
            .as_array()
            .unwrap()
            .is_empty());
        assert!(playable_url(&json!(["HD"])).is_err());
        assert!(playable_url(&json!([{}, {}])).is_err());
    }

    #[test]
    fn object_values_are_cleaned_and_the_position_is_reset() {
        let result = playable_url(&json!({
            "position": -1,
            "values": [
                {"n": "HD", "v": ""},
                {"n": "4K", "v": "https://example.test/v"}
            ]
        }))
        .unwrap();
        assert!(result.playable);
        assert_eq!(
            json!({
                "position": 0,
                "values": [{"n": "4K", "v": "https://example.test/v"}]
            }),
            result.url
        );
        assert!(playable_url(&json!({"values": [{}]})).is_err());
        assert!(playable_url(&json!({})).is_err());
    }

    #[test]
    fn malformed_shapes_are_rejected() {
        assert!(playable_url(&Value::Null).is_err());
        assert!(playable_url(&json!(true)).is_err());
        assert!(playable_url(&json!(123)).is_err());
    }

    #[test]
    fn json_output_carries_either_the_cleaned_url_or_the_fixed_error() {
        let ok = playable_url_json(r#"["bad","","good","https://example.test/v"]"#);
        assert!(ok.contains("\"ok\":true"));
        assert!(ok.contains("\"playable\":true"));
        assert!(ok.contains("\"url\":[\"good\",\"https://example.test/v\"]"));
        let bad = playable_url_json("null");
        assert!(bad.contains("\"ok\":false"));
        assert!(bad.contains("\"error\":\"Player URL unavailable\""));
        assert!(playable_url_json("{").contains("\"error\":\"Invalid player URL schema\""));
    }
}
