//! Image request headers: the `@Headers=`/`@Cookie=`/`@Referer=`/`@User-Agent=` suffixes
//! used by source poster fields, plus the CDN referer rules. Glide and its `LazyHeaders`
//! builder stay on Android; this module decides the final URL and header set.

use serde_json::{Map, Value};

const DEFAULT_USER_AGENT: &str = "Mozilla/5.0";
const DOUBAN_REFERER: &str = "https://movie.douban.com/";
const DOUBAN_HOST_SUFFIX: &str = ".doubanio.com";
const REFERER_HOSTS: [&str; 2] = ["img.liangzipic.com", "img.ffzy888.com"];

#[derive(Debug, PartialEq)]
pub struct ImageRequest {
    pub url: String,
    pub headers: Vec<(String, String)>,
}

impl ImageRequest {
    fn set(&mut self, key: String, value: String) {
        if let Some(slot) = self.headers.iter_mut().find(|(name, _)| name == &key) {
            slot.1 = value;
        } else {
            self.headers.push((key, value));
        }
    }
}

fn valid_scheme(scheme: &str) -> bool {
    let mut bytes = scheme.bytes();
    match bytes.next() {
        Some(first) if first.is_ascii_alphabetic() => {}
        _ => return false,
    }
    bytes.all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'-' | b'.'))
}

/// The `getHost()` equivalent for the reference used by the host-specific referer rules.
fn host_of(source: &str) -> Option<String> {
    let scheme_end = source.find("://")?;
    if !valid_scheme(&source[..scheme_end]) {
        return None;
    }
    let rest = &source[scheme_end + 3..];
    let end = rest
        .find(|ch: char| matches!(ch, '/' | '?' | '#'))
        .unwrap_or(rest.len());
    let authority = &rest[..end];
    let host_port = match authority.rfind('@') {
        Some(index) => &authority[index + 1..],
        None => authority,
    };
    let host = if host_port.starts_with('[') {
        &host_port[..=host_port.find(']')?]
    } else {
        match host_port.find(':') {
            Some(index) => &host_port[..index],
            None => host_port,
        }
    };
    if host.is_empty() {
        return None;
    }
    if !host.bytes().all(|byte| {
        byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'[' | b']' | b':')
    }) {
        return None;
    }
    Some(host.to_ascii_lowercase())
}

/// The text between `key` and the following `@`, matching Java's `contains` + `split` pair.
fn param<'a>(url: &'a str, key: &str) -> Option<&'a str> {
    let start = url.find(key)? + key.len();
    let rest = &url[start..];
    let end = rest.find('@').unwrap_or(rest.len());
    Some(&rest[..end])
}

fn fix_header(key: &str) -> String {
    if key.eq_ignore_ascii_case("User-Agent") {
        "User-Agent".to_string()
    } else if key.eq_ignore_ascii_case("Referer") {
        "Referer".to_string()
    } else if key.eq_ignore_ascii_case("Cookie") {
        "Cookie".to_string()
    } else {
        key.to_string()
    }
}

/// Gson's `getAsString()` for primitives, with `Json.safeString` trimming and `""` fallback.
fn header_value(value: &Value) -> String {
    match value {
        Value::String(text) => text.trim().to_string(),
        Value::Number(number) => number.to_string(),
        Value::Bool(flag) => flag.to_string(),
        _ => String::new(),
    }
}

fn header_object(text: &str) -> Option<Map<String, Value>> {
    let value: Value = serde_json::from_str(text).ok()?;
    match value {
        Value::Object(object) => Some(object),
        Value::String(inner) => match serde_json::from_str::<Value>(&inner) {
            Ok(Value::Object(object)) => Some(object),
            _ => Some(Map::new()),
        },
        _ => Some(Map::new()),
    }
}

pub fn parse(url: &str) -> Option<ImageRequest> {
    if url == "@" {
        return None;
    }
    let mut request = ImageRequest {
        url: url.to_string(),
        headers: vec![("User-Agent".to_string(), DEFAULT_USER_AGENT.to_string())],
    };
    if let Some(host) = host_of(url.split('@').next().unwrap_or(url)) {
        if host.ends_with(DOUBAN_HOST_SUFFIX) {
            request.set("Referer".to_string(), DOUBAN_REFERER.to_string());
            request.set("User-Agent".to_string(), DEFAULT_USER_AGENT.to_string());
        }
        if REFERER_HOSTS.contains(&host.as_str()) {
            request.set("Referer".to_string(), format!("https://{host}/"));
        }
    }

    let mut truncated = false;
    if let Some(text) = param(url, "@Headers=") {
        truncated = true;
        let headers = header_object(text)?;
        for (key, value) in headers {
            request.set(fix_header(&key), header_value(&value));
        }
    }
    if let Some(cookie) = param(url, "@Cookie=") {
        truncated = true;
        request.set("Cookie".to_string(), cookie.to_string());
    }
    if let Some(referer) = param(url, "@Referer=") {
        truncated = true;
        request.set("Referer".to_string(), referer.to_string());
    }
    if let Some(user_agent) = param(url, "@User-Agent=") {
        truncated = true;
        request.set("User-Agent".to_string(), user_agent.to_string());
    }
    if truncated {
        request.url = url.split('@').next().unwrap_or_default().to_string();
    }
    Some(request)
}

pub fn parse_json(url: &str) -> Option<String> {
    let request = parse(url)?;
    let mut headers = Map::new();
    for (key, value) in request.headers {
        headers.insert(key, Value::String(value));
    }
    let mut result = Map::new();
    result.insert("url".to_string(), Value::String(request.url));
    result.insert("headers".to_string(), Value::Object(headers));
    Some(Value::Object(result).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn headers(request: &ImageRequest) -> Vec<(String, String)> {
        request
            .headers
            .iter()
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect()
    }

    #[test]
    fn plain_url_gets_the_browser_agent() {
        let request = parse("https://image.example/poster.jpg").unwrap();
        assert_eq!(request.url, "https://image.example/poster.jpg");
        assert_eq!(
            headers(&request),
            vec![("User-Agent".to_string(), "Mozilla/5.0".to_string())]
        );
    }

    #[test]
    fn douban_cdn_gets_the_movie_referer() {
        let request = parse("https://img9.doubanio.com/view/photo.jpg").unwrap();
        assert_eq!(
            headers(&request),
            vec![
                ("User-Agent".to_string(), "Mozilla/5.0".to_string()),
                (
                    "Referer".to_string(),
                    "https://movie.douban.com/".to_string()
                ),
            ]
        );
    }

    #[test]
    fn the_douban_rule_needs_the_subdomain_suffix() {
        let request = parse("https://doubanio.com/view/photo.jpg").unwrap();
        assert_eq!(request.headers.len(), 1);
    }

    #[test]
    fn mirror_hosts_refer_to_themselves() {
        let request = parse("https://img.ffzy888.com/upload/a.jpg").unwrap();
        assert_eq!(
            headers(&request),
            vec![
                ("User-Agent".to_string(), "Mozilla/5.0".to_string()),
                (
                    "Referer".to_string(),
                    "https://img.ffzy888.com/".to_string()
                ),
            ]
        );
        let request = parse("https://img.liangzipic.com/upload/a.jpg?x=1").unwrap();
        assert_eq!(
            headers(&request),
            vec![
                ("User-Agent".to_string(), "Mozilla/5.0".to_string()),
                (
                    "Referer".to_string(),
                    "https://img.liangzipic.com/".to_string()
                ),
            ]
        );
    }

    #[test]
    fn the_host_rule_ignores_the_port_and_case() {
        let request = parse("HTTPS://IMG.FFZY888.COM:8443/upload/a.jpg").unwrap();
        assert_eq!(
            headers(&request),
            vec![
                ("User-Agent".to_string(), "Mozilla/5.0".to_string()),
                (
                    "Referer".to_string(),
                    "https://img.ffzy888.com/".to_string()
                ),
            ]
        );
    }

    #[test]
    fn header_suffixes_are_cut_from_the_url() {
        let request = parse(r#"https://a/p.jpg@Headers={"Referer":"https://r/","X":"y"}"#).unwrap();
        assert_eq!(request.url, "https://a/p.jpg");
        assert_eq!(
            headers(&request),
            vec![
                ("User-Agent".to_string(), "Mozilla/5.0".to_string()),
                ("Referer".to_string(), "https://r/".to_string()),
                ("X".to_string(), "y".to_string()),
            ]
        );
    }

    #[test]
    fn later_suffixes_override_headers_json() {
        let request = parse(
            r#"https://a/p.jpg@Headers={"referer":"https://json/","cookie":"a=b"}@Cookie=c=d@Referer=https://r/@User-Agent=Foo/1.0"#,
        )
        .unwrap();
        assert_eq!(request.url, "https://a/p.jpg");
        assert_eq!(
            headers(&request),
            vec![
                ("User-Agent".to_string(), "Foo/1.0".to_string()),
                ("Cookie".to_string(), "c=d".to_string()),
                ("Referer".to_string(), "https://r/".to_string()),
            ]
        );
    }

    #[test]
    fn header_json_values_are_trimmed() {
        let request = parse("https://a/p.jpg@Headers={ \"X\": \"  y  \" }").unwrap();
        assert!(headers(&request).contains(&("X".to_string(), "y".to_string())));
    }

    #[test]
    fn non_object_header_json_yields_no_extra_headers() {
        let request = parse("https://a/p.jpg@Headers=[1,2]").unwrap();
        assert_eq!(request.headers.len(), 1);
        let request = parse(r#"https://a/p.jpg@Headers="{\"X\":\"y\"}""#).unwrap();
        assert!(headers(&request).contains(&("X".to_string(), "y".to_string())));
    }

    #[test]
    fn invalid_header_json_asks_java_to_retry() {
        assert_eq!(parse("https://a/p.jpg@Headers={"), None);
        assert_eq!(parse("https://a/p.jpg@Headers=@"), None);
    }

    #[test]
    fn an_at_sign_alone_is_left_to_java() {
        assert_eq!(parse("@"), None);
        assert_eq!(parse("@Headers={}").unwrap().url, "");
    }

    #[test]
    fn query_at_signs_are_preserved_without_a_suffix() {
        let request = parse("https://a/p.jpg?mail=a@b").unwrap();
        assert_eq!(request.url, "https://a/p.jpg?mail=a@b");
    }

    #[test]
    fn json_bundle_carries_the_final_url() {
        let json = parse_json("https://img.ffzy888.com/a.jpg@Cookie=x").unwrap();
        let value: Value = serde_json::from_str(&json).unwrap();
        assert_eq!(value["url"], "https://img.ffzy888.com/a.jpg");
        assert_eq!(value["headers"]["Referer"], "https://img.ffzy888.com/");
        assert_eq!(value["headers"]["Cookie"], "x");
        assert_eq!(value["headers"]["User-Agent"], "Mozilla/5.0");
    }
}
