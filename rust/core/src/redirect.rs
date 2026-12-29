//! Redirect policy used by `ProxyRedirectInterceptor`.
//!
//! OkHttp still performs the request, resolves the Location and builds the response chain. Rust
//! decides whether to follow, whether to turn the request into a GET and whether credentials from
//! the previous origin may be reused.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RedirectInput {
    #[serde(default)]
    pub code: i32,
    #[serde(default)]
    pub method: String,
    #[serde(default)]
    pub follow_ssl_redirects: bool,
    #[serde(default)]
    pub source_scheme: String,
    #[serde(default)]
    pub source_host: String,
    #[serde(default)]
    pub source_port: i32,
    #[serde(default)]
    pub target_scheme: String,
    #[serde(default)]
    pub target_host: String,
    #[serde(default)]
    pub target_port: i32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RedirectAction {
    pub follow: bool,
    pub to_get: bool,
    pub drop_authorization: bool,
}

fn redirects_to_get(method: &str, code: i32) -> bool {
    if code == 303 {
        return method != "PROPFIND";
    }
    if code == 307 || code == 308 {
        return false;
    }
    method != "PROPFIND" && method != "QUERY"
}

pub fn decide(input: &RedirectInput) -> RedirectAction {
    let same_scheme = input.source_scheme == input.target_scheme;
    let same_origin = same_scheme
        && input.source_host == input.target_host
        && input.source_port == input.target_port;
    let method = input.method.as_str();
    RedirectAction {
        follow: same_scheme || input.follow_ssl_redirects,
        to_get: method != "GET" && method != "HEAD" && redirects_to_get(method, input.code),
        drop_authorization: !same_origin,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(code: i32, method: &str, source: &str, target: &str) -> RedirectInput {
        RedirectInput {
            code,
            method: method.to_string(),
            follow_ssl_redirects: true,
            source_scheme: source.to_string(),
            source_host: "a.example.com".to_string(),
            source_port: 443,
            target_scheme: target.to_string(),
            target_host: "a.example.com".to_string(),
            target_port: 443,
        }
    }

    #[test]
    fn post_302_becomes_get() {
        let action = decide(&input(302, "POST", "https", "https"));
        assert!(action.follow);
        assert!(action.to_get);
        assert!(!action.drop_authorization);
    }

    #[test]
    fn post_307_keeps_method_and_body() {
        let action = decide(&input(307, "POST", "https", "https"));
        assert!(action.follow);
        assert!(!action.to_get);
    }

    #[test]
    fn propfind_303_keeps_method() {
        let action = decide(&input(303, "PROPFIND", "https", "https"));
        assert!(!action.to_get);
    }

    #[test]
    fn query_302_keeps_method() {
        let action = decide(&input(302, "QUERY", "https", "https"));
        assert!(!action.to_get);
    }

    #[test]
    fn cross_scheme_follow_depends_on_the_flag() {
        let mut input = input(302, "GET", "https", "http");
        assert!(decide(&input).follow);
        input.follow_ssl_redirects = false;
        assert!(!decide(&input).follow);
    }

    #[test]
    fn cross_origin_drops_authorization() {
        let mut input = input(302, "GET", "https", "https");
        input.target_host = "b.example.com".to_string();
        assert!(decide(&input).drop_authorization);
        input.target_host = "a.example.com".to_string();
        input.target_port = 8443;
        assert!(decide(&input).drop_authorization);
    }
}
