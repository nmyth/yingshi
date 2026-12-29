//! Update transport policy: the GitHub hosts the updater may talk to and the API status messages.
//!
//! OkHttp still owns DNS, TLS, redirects and the response body; this module decides whether an
//! address is acceptable and what an API status means.

use url::Url;

pub const GITHUB_HOSTS: [&str; 4] = [
    "api.github.com",
    "github.com",
    "release-assets.githubusercontent.com",
    "objects.githubusercontent.com",
];

/// Empty when the URL is an acceptable GitHub update address; otherwise the message to show.
pub fn validate(url: &str) -> String {
    let Ok(parsed) = Url::parse(url) else {
        return "更新服务地址无效".to_string();
    };
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return "更新服务地址无效".to_string();
    }
    if parsed.scheme() != "https" {
        return "更新服务必须使用 HTTPS".to_string();
    }
    if parsed.port_or_known_default() != Some(443)
        || !GITHUB_HOSTS.contains(&parsed.host_str().unwrap_or(""))
    {
        return "更新地址不属于 GitHub 官方发布服务".to_string();
    }
    String::new()
}

pub fn is_redirect(code: i32) -> bool {
    matches!(code, 301 | 302 | 303 | 307 | 308)
}

/// The message for a GitHub API failure, or `None` when the status needs no special handling.
pub fn api_error(
    host: &str,
    code: i32,
    remaining: Option<&str>,
    retry_after: Option<&str>,
) -> Option<&'static str> {
    if host != "api.github.com" {
        return None;
    }
    if code == 429 || (code == 403 && (remaining == Some("0") || retry_after.is_some())) {
        return Some("GitHub 检查次数暂时受限，请稍后重试");
    }
    if code == 403 {
        return Some("GitHub 暂时拒绝访问，请稍后重试");
    }
    if code == 404 {
        return Some("未找到 GitHub 发布版本或更新资源");
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_official_api_and_observed_asset_hosts() {
        for host in GITHUB_HOSTS {
            assert_eq!(validate(&format!("https://{host}/release")), "", "{host}");
        }
    }

    #[test]
    fn rejects_untrusted_targets_and_credentials() {
        for url in [
            "https://github.com.evil.example/release",
            "https://evil.example/",
            "https://githubusercontent.com/",
            "https://github.com:8443/release",
            "https://user:password@github.com/release",
            "http://github.com/release",
            "",
            "not a URL",
        ] {
            assert!(!validate(url).is_empty(), "{url}");
        }
    }

    #[test]
    fn refuses_every_non_github_server() {
        for url in [
            "https://updates.example:8443/version.json",
            "https://203.0.113.5:18443/ysc/latest.json",
            "https://cdn.example/app.apk",
        ] {
            assert!(!validate(url).is_empty(), "{url}");
        }
    }

    #[test]
    fn only_recognizes_get_redirect_statuses() {
        for code in [301, 302, 303, 307, 308] {
            assert!(is_redirect(code), "{code}");
        }
        for code in [200, 204, 300, 304, 305, 400, 404, 429] {
            assert!(!is_redirect(code), "{code}");
        }
    }

    #[test]
    fn distinguishes_rate_limits_and_missing_releases_from_other_http_failures() {
        let api = "api.github.com";
        assert!(api_error(api, 403, Some("0"), None)
            .unwrap()
            .contains("受限"));
        assert!(api_error(api, 403, None, Some("60"))
            .unwrap()
            .contains("受限"));
        assert!(api_error(api, 429, None, None).unwrap().contains("受限"));
        assert!(api_error(api, 403, Some("10"), None)
            .unwrap()
            .contains("拒绝"));
        assert!(api_error(api, 404, None, None).unwrap().contains("未找到"));
        assert_eq!(api_error(api, 200, None, None), None);
        assert_eq!(api_error(api, 503, None, None), None);
        assert_eq!(api_error("github.com", 404, None, None), None);
    }
}
