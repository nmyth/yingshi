use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("invalid json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("配置中没有可用站点")]
    NoSites,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SiteSummary {
    pub key: String,
    pub name: String,
    pub api: String,
    pub api_kind: &'static str,
    pub searchable: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigSummary {
    pub site_count: usize,
    pub live_count: usize,
    pub parse_count: usize,
    pub flag_count: usize,
    pub sites: Vec<SiteSummary>,
    pub flags: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
struct RawConfig {
    #[serde(default)]
    sites: Vec<RawSite>,
    #[serde(default)]
    lives: Vec<RawSite>,
    #[serde(default)]
    parses: Vec<RawParse>,
    #[serde(default)]
    flags: Vec<String>,
}

#[allow(dead_code)]
#[derive(Debug, Default, Deserialize)]
struct RawSite {
    #[serde(default)]
    key: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    api: String,
    #[serde(default)]
    searchable: Option<i32>,
    #[serde(default)]
    ext: Option<Value>,
}

#[allow(dead_code)]
#[derive(Debug, Default, Deserialize)]
struct RawParse {
    #[serde(default)]
    name: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    api: String,
    #[serde(default)]
    ext: Option<Value>,
}

/// Mirrors `SiteApi.apiLabel`: the Java side only needs the transport class, not the whole API.
pub fn api_kind(api: &str) -> &'static str {
    if api.is_empty() {
        "none"
    } else if api.starts_with("csp_") {
        "csp"
    } else if api.contains(".js") {
        "js"
    } else if api.contains(".py") {
        "py"
    } else {
        "http"
    }
}

pub fn parse_config(json: &str) -> Result<ConfigSummary, ConfigError> {
    let raw: RawConfig = serde_json::from_str(json)?;
    if raw.sites.is_empty() {
        return Err(ConfigError::NoSites);
    }
    let sites = raw
        .sites
        .iter()
        .map(|site| SiteSummary {
            key: site.key.clone(),
            name: site.name.clone(),
            api: site.api.clone(),
            api_kind: api_kind(&site.api),
            searchable: site.searchable.unwrap_or(1) != 0,
        })
        .collect();
    Ok(ConfigSummary {
        site_count: raw.sites.len(),
        live_count: raw.lives.len(),
        parse_count: raw.parses.len(),
        flag_count: raw.flags.len(),
        sites,
        flags: raw.flags,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sites_lives_parses_and_flags() {
        let json = r#"{
            "sites": [
                {"key":"a","name":"A","api":"csp_AppYsV2","searchable":1},
                {"key":"b","name":"B","api":"https://b.example/api.php/provide/vod","searchable":0},
                {"key":"c","name":"C","api":"csp_X","ext":{"a":1}}
            ],
            "lives":[{"key":"l","name":"Live","api":"csp_Live"}],
            "parses":[{"name":"p","type":1,"url":"https://p.example"}],
            "flags":["youku","qq"]
        }"#;
        let summary = parse_config(json).unwrap();
        assert_eq!(summary.site_count, 3);
        assert_eq!(summary.live_count, 1);
        assert_eq!(summary.parse_count, 1);
        assert_eq!(summary.flag_count, 2);
        assert_eq!(summary.sites[0].api_kind, "csp");
        assert_eq!(summary.sites[1].api_kind, "http");
        assert!(!summary.sites[1].searchable);
    }

    #[test]
    fn rejects_empty_sites() {
        assert!(matches!(
            parse_config(r#"{"sites":[]}"#),
            Err(ConfigError::NoSites)
        ));
        assert!(matches!(parse_config(r#"{}"#), Err(ConfigError::NoSites)));
    }
}
