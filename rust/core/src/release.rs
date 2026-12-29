//! Release metadata: numeric version comparison and the update notes shown in the update window.
//!
//! The notes are GitHub Markdown. Hidden comments carry the publisher's minimum version and an
//! optional reason; they are read here and never shown.

use std::sync::OnceLock;

use regex::Regex;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub tag: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Notes {
    pub min_version: String,
    pub important_reason: String,
    pub plain: String,
    pub items: Vec<Item>,
}

fn version_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| {
        Regex::new(r"\A[0-9]{1,9}(?:\.[0-9]{1,9}){0,3}\z").expect("valid version pattern")
    })
}

fn comment_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| Regex::new(r"(?s)<!--(.*?)-->").expect("valid comment pattern"))
}

fn min_version_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| {
        Regex::new(r"\A\s*ysc-min-version\s*:\s*(\S+)\s*\z").expect("valid min-version pattern")
    })
}

fn important_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| {
        Regex::new(r"(?s)\A\s*ysc-important\s*:\s*(.*?)\s*\z").expect("valid important pattern")
    })
}

fn heading_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| Regex::new(r"(?m)^#{1,6}\s+").expect("valid heading pattern"))
}

fn bullet_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| Regex::new(r"^(?:[-*+]|[0-9]+[.)])\s+").expect("valid bullet pattern"))
}

fn marker_version_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| Regex::new(r"[0-9]+\.[0-9]+").expect("valid marker version pattern"))
}

fn bold_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| Regex::new(r"\*\*([^*]+)\*\*").expect("valid bold pattern"))
}

fn link_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| Regex::new(r"\[([^\]]+)\]\([^\s)]+\)").expect("valid link pattern"))
}

fn code_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| Regex::new(r"`([^`]+)`").expect("valid code pattern"))
}

/// Numeric x.y.z comparison; anything malformed is never treated as newer.
pub fn newer(candidate: &str, current: &str) -> bool {
    if candidate.is_empty() || current.is_empty() {
        return false;
    }
    if !version_re().is_match(candidate) || !version_re().is_match(current) {
        return false;
    }
    let left: Vec<u64> = candidate
        .split('.')
        .filter_map(|part| part.parse().ok())
        .collect();
    let right: Vec<u64> = current
        .split('.')
        .filter_map(|part| part.parse().ok())
        .collect();
    for index in 0..left.len().max(right.len()) {
        let x = left.get(index).copied().unwrap_or(0);
        let y = right.get(index).copied().unwrap_or(0);
        if x != y {
            return x > y;
        }
    }
    false
}

/// This build must update: it is below the release's declared minimum, which the release itself satisfies.
pub fn mandatory(minimum: &str, release: &str, current: &str) -> bool {
    newer(minimum, current) && !newer(minimum, release)
}

/// Parse the notes once: hidden markers, plain text and the tagged bullet rows.
pub fn notes(text: &str) -> Notes {
    Notes {
        min_version: marker(text, min_version_re()),
        important_reason: marker(text, important_re()),
        plain: plain(text),
        items: items(text),
    }
}

fn marker(text: &str, pattern: &Regex) -> String {
    for comment in comment_re().captures_iter(text) {
        let body = comment.get(1).map(|value| value.as_str()).unwrap_or("");
        if let Some(value) = pattern.captures(body) {
            return value
                .get(1)
                .map(|item| item.as_str().trim().to_string())
                .unwrap_or_default();
        }
    }
    String::new()
}

fn visible(text: &str) -> String {
    comment_re().replace_all(text, "").into_owned()
}

fn inline(text: &str) -> String {
    let bold = bold_re().replace_all(text, "$1");
    let link = link_re().replace_all(&bold, "$1");
    code_re().replace_all(&link, "$1").into_owned()
}

fn plain(text: &str) -> String {
    let visible = visible(text);
    inline(&heading_re().replace_all(&visible, ""))
        .trim()
        .to_string()
}

fn items(text: &str) -> Vec<Item> {
    if text.trim().is_empty() {
        return Vec::new();
    }
    let mut items = Vec::new();
    let mut tag = String::new();
    for raw in visible(text).lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(heading) = heading_re().find(line) {
            let title = inline(line[heading.end()..].trim()).trim().to_string();
            // "影视仓 1.3.0" titles the whole release; the dialog header already shows the version.
            if !marker_version_re().is_match(&title) {
                tag = title;
            }
            continue;
        }
        let body = match bullet_re().find(line) {
            Some(bullet) => inline(line[bullet.end()..].trim()).trim().to_string(),
            None => inline(line).trim().to_string(),
        };
        if !body.is_empty() {
            items.push(Item {
                tag: tag.clone(),
                text: body,
            });
        }
    }
    items
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOTES: &str = "## 影视仓 1.3.0\n\n### 版本更新\n- 每次打开应用都会检查是否有新版本。\n\
- **启动**时提示一次。\n\n### 下载说明\n- 大多数电视请选 `arm64-v8a`；见[说明](https://example.com/a)。\n";

    #[test]
    fn compares_each_number_not_text() {
        assert!(newer("1.2.0", "1.1.0"));
        assert!(newer("1.10.0", "1.9.9"));
        assert!(newer("2.0", "1.99.99"));
        assert!(!newer("1.1.0", "1.2.0"));
        assert!(!newer("1.2.0", "1.2.0"));
        assert!(!newer("1.2", "1.2.0"));
    }

    #[test]
    fn mandatory_only_below_minimum_that_the_release_satisfies() {
        assert!(mandatory("1.3.0", "1.3.0", "1.2.0"));
        assert!(mandatory("1.3.0", "1.5.0", "1.2.9"));
        assert!(!mandatory("1.3.0", "1.5.0", "1.3.0"));
        assert!(!mandatory("1.3.0", "1.5.0", "1.4.0"));
        // A minimum above the release itself is a publishing mistake; installing it could never satisfy it.
        assert!(!mandatory("1.6.0", "1.5.0", "1.2.0"));
        assert!(!mandatory("", "1.5.0", "1.2.0"));
        assert!(!mandatory("v1.3", "1.5.0", "1.2.0"));
    }

    #[test]
    fn malformed_versions_are_never_newer() {
        assert!(!newer("", "1.1.0"));
        assert!(!newer("v1.2.0", "1.1.0"));
        assert!(!newer("1.2.0-beta", "1.1.0"));
        assert!(!newer("99999999999.0.0", "1.1.0"));
    }

    #[test]
    fn section_headings_tag_their_bullets() {
        let value = notes(NOTES);
        assert_eq!(value.items.len(), 3);
        assert_eq!(
            value.items[0],
            Item {
                tag: "版本更新".to_string(),
                text: "每次打开应用都会检查是否有新版本。".to_string()
            }
        );
        assert_eq!(
            value.items[1],
            Item {
                tag: "版本更新".to_string(),
                text: "启动时提示一次。".to_string()
            }
        );
        assert_eq!(
            value.items[2],
            Item {
                tag: "下载说明".to_string(),
                text: "大多数电视请选 arm64-v8a；见说明。".to_string()
            }
        );
    }

    #[test]
    fn untagged_text_and_numbered_lists_are_kept() {
        let value = notes("修复若干问题\n1. 第一项\n2) 第二项");
        assert_eq!(
            value.items,
            vec![
                Item {
                    tag: String::new(),
                    text: "修复若干问题".to_string()
                },
                Item {
                    tag: String::new(),
                    text: "第一项".to_string()
                },
                Item {
                    tag: String::new(),
                    text: "第二项".to_string()
                }
            ]
        );
    }

    #[test]
    fn empty_notes_have_no_items() {
        assert!(notes("").items.is_empty());
        assert!(notes("  \n ").items.is_empty());
    }

    #[test]
    fn hidden_markers_are_read_but_never_shown() {
        let text =
            "<!-- ysc-min-version: 1.3.0 -->\n<!-- ysc-important: 旧版本无法播放网盘资源 -->\n\
### 修复\n- 修复网盘播放\n<!-- 普通备注 -->";
        let value = notes(text);
        assert_eq!(value.min_version, "1.3.0");
        assert_eq!(value.important_reason, "旧版本无法播放网盘资源");
        assert_eq!(
            value.items,
            vec![Item {
                tag: "修复".to_string(),
                text: "修复网盘播放".to_string()
            }]
        );
        assert_eq!(value.plain, "修复\n- 修复网盘播放");
    }

    #[test]
    fn notes_without_markers_are_optional() {
        assert_eq!(notes(NOTES).min_version, "");
        assert_eq!(notes(NOTES).important_reason, "");
        assert_eq!(notes("").min_version, "");
        assert_eq!(notes("ysc-min-version: 1.3.0").min_version, "");
    }

    #[test]
    fn plain_text_drops_markdown() {
        assert_eq!(
            notes(NOTES).plain,
            "影视仓 1.3.0\n\n版本更新\n- 每次打开应用都会检查是否有新版本。\n- 启动时提示一次。\n\n下载说明\n- 大多数电视请选 arm64-v8a；见说明。"
        );
    }
}
