//! Danmaku response limits and charset resolution. The HTTP body and charset objects stay in
//! Java because they own OkHttp and `java.nio.charset`.

use serde::Serialize;

pub const MAX_RESPONSE_BYTES: i64 = 2 * 1024 * 1024;

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    pub too_large: bool,
    pub capacity: usize,
    pub charset: String,
}

fn split_parameters(value: &str) -> Option<Vec<&str>> {
    let mut parts = Vec::new();
    let mut start = 0;
    let mut quoted = false;
    let mut escaped = false;
    for (index, character) in value.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match character {
            '\\' if quoted => escaped = true,
            '"' => quoted = !quoted,
            ';' if !quoted => {
                parts.push(&value[start..index]);
                start = index + 1;
            }
            _ => {}
        }
    }
    if quoted || escaped {
        return None;
    }
    parts.push(&value[start..]);
    Some(parts)
}

fn unquote(value: &str) -> Option<String> {
    let value = value.trim();
    if !value.starts_with('"') {
        return (!value.contains('"'))
            .then(|| value.to_string())
            .filter(|value| !value.is_empty());
    }
    if !value.ends_with('"') || value.len() < 2 {
        return None;
    }
    let mut result = String::new();
    let mut escaped = false;
    for character in value[1..value.len() - 1].chars() {
        if escaped {
            result.push(character);
            escaped = false;
        } else if character == '\\' {
            escaped = true;
        } else if character == '"' {
            return None;
        } else {
            result.push(character);
        }
    }
    (!escaped && !result.is_empty()).then_some(result)
}

fn charset_name(value: &str) -> bool {
    value
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b':'))
}

pub fn charset(content_type: &str) -> Option<String> {
    if content_type.trim().is_empty() {
        return Some("UTF-8".to_string());
    }
    let parameters = split_parameters(content_type)?;
    let mut found = None;
    for parameter in parameters.iter().skip(1) {
        let Some((name, value)) = parameter.split_once('=') else {
            continue;
        };
        if !name.trim().eq_ignore_ascii_case("charset") {
            continue;
        }
        if found.is_some() {
            return None;
        }
        let value = unquote(value)?;
        if !charset_name(&value) {
            return None;
        }
        found = Some(value);
    }
    Some(found.unwrap_or_else(|| "UTF-8".to_string()))
}

pub fn plan(content_length: i64, content_type: &str) -> Option<Plan> {
    let charset = charset(content_type)?;
    Some(Plan {
        too_large: content_length > MAX_RESPONSE_BYTES,
        capacity: content_length.clamp(0, MAX_RESPONSE_BYTES) as usize,
        charset,
    })
}

pub fn plan_json(content_length: i64, content_type: &str) -> Option<String> {
    serde_json::to_string(&plan(content_length, content_type)?).ok()
}

pub fn chunk_over(total: i64, count: i64) -> bool {
    let total = total.max(0);
    total > MAX_RESPONSE_BYTES || count > MAX_RESPONSE_BYTES - total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declared_lengths_over_the_cap_are_rejected() {
        assert!(!plan(MAX_RESPONSE_BYTES, "").unwrap().too_large);
        let plan = plan(MAX_RESPONSE_BYTES + 1, "").unwrap();
        assert!(plan.too_large);
        assert_eq!(MAX_RESPONSE_BYTES as usize, plan.capacity);
    }

    #[test]
    fn unknown_and_short_lengths_produce_a_useful_capacity() {
        assert_eq!(0, plan(-1, "").unwrap().capacity);
        assert_eq!(4096, plan(4096, "").unwrap().capacity);
    }

    #[test]
    fn charset_parameters_are_case_insensitive_and_quoted() {
        assert_eq!(
            Some("GBK".to_string()),
            charset("application/json; charset=GBK")
        );
        assert_eq!(
            Some("utf-8".to_string()),
            charset("application/json; Charset=\"utf-8\"")
        );
        assert_eq!(Some("UTF-8".to_string()), charset("application/json"));
        assert_eq!(Some("UTF-8".to_string()), charset(""));
    }

    #[test]
    fn malformed_charset_parameters_ask_for_the_java_fallback() {
        assert_eq!(None, charset("application/json; charset=\"utf-8"));
        assert_eq!(None, charset("application/json; charset=utf 8"));
        assert_eq!(
            None,
            charset("application/json; charset=utf-8; charset=GBK")
        );
        assert_eq!(None, charset("application/json; charset=\"\""));
    }

    #[test]
    fn chunk_accounting_keeps_the_last_byte_inside_the_cap() {
        assert!(!chunk_over(0, MAX_RESPONSE_BYTES));
        assert!(chunk_over(0, MAX_RESPONSE_BYTES + 1));
        assert!(!chunk_over(MAX_RESPONSE_BYTES - 1, 1));
        assert!(chunk_over(MAX_RESPONSE_BYTES, 1));
        assert!(chunk_over(MAX_RESPONSE_BYTES + 10, 0));
    }

    #[test]
    fn plan_json_carries_the_camel_case_fields() {
        let json = plan_json(4096, "application/json; charset=GBK").unwrap();
        assert!(json.contains("\"tooLarge\":false"));
        assert!(json.contains("\"capacity\":4096"));
        assert!(json.contains("\"charset\":\"GBK\""));
    }
}
