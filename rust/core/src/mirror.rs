//! The optional publisher mirror: an HTTPS directory that stores copies of GitHub release assets.
//!
//! GitHub remains the source of truth. These rules only decide which local URLs may be used and
//! whether a URL still belongs to the configured mirror.

use std::sync::OnceLock;

use regex::Regex;
use url::Url;

pub const RELEASE_DOWNLOAD: &str = "https://github.com/LuckyWDGS/YingShiCang/releases/download/";

fn asset_path_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| {
        Regex::new(r"\Av?[0-9]+\.[0-9]+\.[0-9]+/[A-Za-z0-9][A-Za-z0-9._-]{0,199}\z")
            .expect("valid mirror asset pattern")
    })
}

/// Normalize an HTTPS directory; `None` when the build has no valid mirror address.
pub fn base(value: &str) -> Option<String> {
    let text = value.trim();
    if text.is_empty() {
        return None;
    }
    let directory = if text.ends_with('/') {
        text.to_string()
    } else {
        format!("{text}/")
    };
    let url = Url::parse(&directory).ok()?;
    if url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return None;
    }
    Some(url.as_str().to_string())
}

/// The mirror copy of a published GitHub asset, or `None` when the URL is not one.
pub fn asset_url(directory: &str, github_url: &str) -> Option<String> {
    let base = base(directory)?;
    let path = github_url.strip_prefix(RELEASE_DOWNLOAD)?;
    // tag/file, both already validated by GitHubRelease; refuse anything else.
    if path.contains("..") || !asset_path_re().is_match(path) {
        return None;
    }
    Some(format!("{base}download/{path}"))
}

/// True when the URL uses the mirror's host, port and path prefix.
pub fn owns(directory: &str, url: &str) -> bool {
    let Some(base) = base(directory) else {
        return false;
    };
    let Ok(base) = Url::parse(&base) else {
        return false;
    };
    let Ok(url) = Url::parse(url) else {
        return false;
    };
    url.scheme() == "https"
        && url.username().is_empty()
        && url.password().is_none()
        && url.host_str() == base.host_str()
        && url.port_or_known_default() == base.port_or_known_default()
        && url.path().starts_with(base.path())
}

#[cfg(test)]
mod tests {
    use super::*;

    const RELEASE: &str = "https://github.com/LuckyWDGS/YingShiCang/releases/download/";

    #[test]
    fn accepts_https_directories_with_or_without_the_closing_slash() {
        assert_eq!(
            base("https://updates.example").as_deref(),
            Some("https://updates.example/")
        );
        assert_eq!(
            base(" https://updates.example/ ").as_deref(),
            Some("https://updates.example/")
        );
        assert_eq!(
            base("https://updates.example/ysc").as_deref(),
            Some("https://updates.example/ysc/")
        );
        assert_eq!(
            base("https://203.0.113.5:18443/ysc/").as_deref(),
            Some("https://203.0.113.5:18443/ysc/")
        );
    }

    #[test]
    fn a_build_without_an_address_has_no_mirror() {
        for url in [
            "",
            "  ",
            "http://updates.example/",
            "https://user:pass@updates.example/",
            "https://updates.example/?a=1",
            "https://updates.example/#top",
            "not a url",
            "updates.example",
        ] {
            assert_eq!(base(url), None, "{url}");
        }
        assert_eq!(
            asset_url("", &format!("{RELEASE}v1.9.0/release-manifest.json")),
            None
        );
        assert!(!owns("", "https://updates.example/latest.json"));
    }

    #[test]
    fn maps_only_published_release_assets() {
        let value = base("https://updates.example").expect("valid base");
        assert_eq!(
            asset_url(
                &value,
                &format!("{RELEASE}v3.6.11/YingShiCang-3.6.11-tv-arm64-v8a.apk")
            )
            .as_deref(),
            Some("https://updates.example/download/v3.6.11/YingShiCang-3.6.11-tv-arm64-v8a.apk")
        );
        assert_eq!(
            asset_url(&value, &format!("{RELEASE}v3.6.11/release-manifest.json")).as_deref(),
            Some("https://updates.example/download/v3.6.11/release-manifest.json")
        );
        for url in [
            "https://evil.example/v1.9.0/a.apk".to_string(),
            format!("{RELEASE}v1.9.0/../x.apk"),
            format!("{RELEASE}latest/a.apk"),
            format!("{RELEASE}v1.9.0/sub/a.apk"),
            format!("{RELEASE}v1.9.0/a.apk?x=1"),
            "https://github.com/Other/Repo/releases/download/v1.9.0/a.apk".to_string(),
        ] {
            assert_eq!(asset_url(&value, &url), None, "{url}");
        }
    }

    #[test]
    fn owns_only_its_own_host_port_and_path() {
        let value = base("https://updates.example/ysc").expect("valid base");
        assert!(owns(&value, "https://updates.example/ysc/latest.json"));
        assert!(owns(
            &value,
            "https://updates.example/ysc/download/v1.9.0/a.apk"
        ));
        for url in [
            "https://updates.example:8443/ysc/latest.json",
            "https://other.example/ysc/latest.json",
            "https://updates.example.evil.example/ysc/latest.json",
            "https://updates.example/other/latest.json",
            "http://updates.example/ysc/latest.json",
            "https://user:pass@updates.example/ysc/latest.json",
            "https://api.github.com/repos/x/y/releases/latest",
        ] {
            assert!(!owns(&value, url), "{url}");
        }
    }
}
