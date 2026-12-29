//! Cloud-drive line rules: family naming, explicit login-failure wording, the readable form of a
//! source's sentence, login-needed/login text, status text and the failing-play count. The
//! `Throwable` walk, preferences and the plugin's encrypted storage stay on Android.

use regex::Regex;
use serde::Deserialize;

pub const QUARK: &str = "quark";
pub const UC: &str = "uc";
pub const BAIDU: &str = "baidu";
pub const FAILING_PLAYS: i32 = 3;

/// The cloud-drive family a line name refers to; anything else is "other".
pub fn family(flag: &str) -> &'static str {
    let value = flag.to_lowercase();
    if ["夸克", "夸父", "quark"]
        .iter()
        .any(|word| value.contains(word))
    {
        QUARK
    } else if value.contains("uc") {
        UC
    } else if ["百度", "嘟嘟", "baidu"]
        .iter()
        .any(|word| value.contains(word))
    {
        BAIDU
    } else if ["阿里", "ali"].iter().any(|word| value.contains(word)) {
        "ali"
    } else if value.contains("115") {
        "115"
    } else if value.contains("123") {
        "123"
    } else if ["迅雷", "xunlei"].iter().any(|word| value.contains(word)) {
        "xunlei"
    } else if ["天翼", "189"].iter().any(|word| value.contains(word)) {
        "tianyi"
    } else if ["移动", "139"].iter().any(|word| value.contains(word)) {
        "yidong"
    } else {
        "other"
    }
}

pub fn needs_scan(family: &str) -> bool {
    matches!(family, QUARK | UC | BAIDU)
}

fn normalized(text: &str) -> String {
    text.to_lowercase().replace(' ', "")
}

/// Only explicit authentication failures are evidence of a possibly expired login.
pub fn expired(text: &str) -> bool {
    let value = normalized(text);
    [
        "登录已过期",
        "登录失效",
        "登录过期",
        "cookie已失效",
        "cookie过期",
        "请重新扫码",
        "请先登录",
    ]
    .iter()
    .any(|word| value.contains(word))
}

/// Never logged in, as the AiNew… plugins put it.
pub fn missing(text: &str) -> bool {
    let value = normalized(text);
    (value.contains("还没有配置") && (value.contains("cookie") || value.contains("登录")))
        || value.contains("请先去配置中心登录")
        || value.contains("未登录")
        || value.contains("尚未登录")
}

/// The source's sentence without its tags ([quark](auth)), addresses or line breaks.
pub fn readable(said: &str) -> String {
    let url = Regex::new(r"https?://[^ \t\n\x0B\f\r]+").expect("url pattern");
    let spaces = Regex::new(r"[ \t\n\x0B\f\r]+").expect("space pattern");
    let lead = Regex::new(r"^(\[[^\]]*\]|\([^)]*\)|[ \t\n\x0B\f\r])+").expect("lead pattern");
    let text = url.replace_all(said, "…");
    let text = spaces.replace_all(&text, " ");
    let text = text.trim_matches(|c: char| c <= ' ');
    let text = lead.replace(text, "");
    if text.encode_utf16().count() > 60 {
        let mut out = String::new();
        let mut units = 0;
        for character in text.chars() {
            units += character.len_utf16();
            if units > 60 {
                break;
            }
            out.push(character);
        }
        out.push('…');
        out
    } else {
        text.to_string()
    }
}

/// `["family", missing, "readable"]` for a line the source refused for want of a login.
pub fn login_needed(flag: &str, said: &str, never: bool) -> String {
    let mut drive = family(flag);
    // The line's name need not name the drive; the source's message usually does.
    if !needs_scan(drive) {
        let named = family(said);
        if needs_scan(named) {
            drive = named;
        }
    }
    format!(
        "[{}, {}, {}]",
        serde_json::to_string(drive).unwrap_or_default(),
        never,
        serde_json::to_string(&readable(said)).unwrap_or_default()
    )
}

pub fn drive_name(family: &str) -> &'static str {
    match family {
        QUARK => "夸克网盘",
        BAIDU => "百度网盘",
        UC => "UC 网盘",
        "ali" => "阿里云盘",
        "115" => "115 网盘",
        "123" => "123 云盘",
        "xunlei" => "迅雷云盘",
        "tianyi" => "天翼云盘",
        "yidong" => "移动云盘",
        _ => "网盘",
    }
}

#[derive(Deserialize)]
pub struct Needed {
    #[serde(default)]
    pub family: String,
    #[serde(default)]
    pub missing: bool,
    #[serde(default)]
    pub said: String,
}

/// What the screen says once lines were refused for want of a login; empty if none was.
pub fn login_text(items: &[Needed]) -> String {
    let mut never: Vec<&str> = Vec::new();
    let mut lost: Vec<&str> = Vec::new();
    let mut said = "";
    for item in items {
        let names = if item.missing { &mut never } else { &mut lost };
        let drive = drive_name(&item.family);
        if !names.contains(&drive) {
            names.push(drive);
        }
        said = &item.said;
    }
    let mut lines: Vec<String> = Vec::new();
    if !never.is_empty() {
        lines.push(format!("{}还没有登录", never.join("、")));
    }
    if !lost.is_empty() {
        lines.push(format!("{}的登录可能已失效", lost.join("、")));
    }
    if !said.is_empty() {
        lines.push(format!("源提示：{}", said));
    }
    lines.join("\n")
}

pub fn login_text_json(json: &str) -> Option<String> {
    let items: Vec<Needed> = serde_json::from_str(json).ok()?;
    Some(login_text(&items))
}

pub fn status_text(name: &str, scanned: bool, failing: bool, known: bool) -> String {
    let state = if !known {
        "状态未知"
    } else if !scanned {
        "未扫码"
    } else if failing {
        "可能已失效"
    } else {
        "已扫码"
    };
    format!("{} {}", name, state)
}

/// A failing play increments up to three; a successful one clears the count.
pub fn failed_count(current: i32, ok: bool) -> i32 {
    if ok {
        0
    } else {
        current.wrapping_add(1).min(FAILING_PLAYS)
    }
}

/// Whether the saved line gives way to the first line.
pub fn entry_uses_first(
    saved_null: bool,
    needs_scan: bool,
    saved_scanned: bool,
    first_scanned: bool,
) -> bool {
    saved_null || (needs_scan && !saved_scanned && first_scanned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_name_their_drive() {
        assert_eq!(family("夸父"), "quark");
        assert_eq!(family("夸克2"), "quark");
        assert_eq!(family("QUARK"), "quark");
        assert_eq!(family("嘟嘟"), "baidu");
        assert_eq!(family("UC"), "uc");
        assert_eq!(family("阿里云盘"), "ali");
        assert_eq!(family("115"), "115");
        assert_eq!(family("123云盘"), "123");
        assert_eq!(family("迅雷"), "xunlei");
        assert_eq!(family("189"), "tianyi");
        assert_eq!(family("139"), "yidong");
        assert_eq!(family("线路一"), "other");
        assert_eq!(family(""), "other");
    }

    #[test]
    fn only_three_families_need_a_scan() {
        assert!(needs_scan("quark"));
        assert!(needs_scan("uc"));
        assert!(needs_scan("baidu"));
        assert!(!needs_scan("ali"));
        assert!(!needs_scan("other"));
    }

    #[test]
    fn only_explicit_login_wording_counts_as_expired() {
        assert!(expired("登录已过期"));
        assert!(expired("Cookie 已失效"));
        assert!(expired("请先登录后重试"));
        assert!(!expired("HTTP 401 unauthorized"));
        assert!(!expired("timeout"));
        assert!(!expired("还没有配置夸克 Cookie，请先去配置中心登录夸克"));
    }

    #[test]
    fn missing_logins_are_told_apart_from_expired_ones() {
        assert!(missing("还没有配置夸克 Cookie，请先去配置中心登录夸克"));
        assert!(missing("未登录"));
        assert!(missing("尚未登录，请扫码"));
        assert!(!missing("登录已过期"));
    }

    #[test]
    fn the_sources_words_lose_tags_and_addresses() {
        assert_eq!(
            readable("[quark] (auth)\n请先登录   https://example.com/login?x=1"),
            "请先登录 …"
        );
        let long = readable(&format!("请先登录{}", "啊".repeat(80)));
        assert_eq!(long.encode_utf16().count(), 61);
        assert!(long.starts_with("请先登录啊") && long.ends_with('…'));
    }

    #[test]
    fn a_login_needed_names_the_drive_from_the_message_when_the_line_does_not() {
        assert_eq!(
            login_needed("线路一", "请先登录夸克网盘 [quark]", false),
            r#"["quark", false, "请先登录夸克网盘 [quark]"]"#
        );
        assert_eq!(
            login_needed("夸克1", "还没有配置夸克 Cookie", true),
            r#"["quark", true, "还没有配置夸克 Cookie"]"#
        );
        assert_eq!(
            login_needed("线路一", "请先登录", false),
            r#"["other", false, "请先登录"]"#
        );
    }

    #[test]
    fn the_login_text_groups_never_and_lost_drives() {
        let items = [
            Needed {
                family: "quark".into(),
                missing: true,
                said: "还没有配置".into(),
            },
            Needed {
                family: "quark".into(),
                missing: true,
                said: "还没有配置".into(),
            },
            Needed {
                family: "baidu".into(),
                missing: false,
                said: "".into(),
            },
            Needed {
                family: "uc".into(),
                missing: false,
                said: "".into(),
            },
        ];
        assert_eq!(
            login_text(&items),
            "夸克网盘还没有登录\n百度网盘、UC 网盘的登录可能已失效"
        );
        assert_eq!(login_text(&[]), "");
    }

    #[test]
    fn status_text_is_honest_about_unknown_state() {
        assert_eq!(status_text("UC", false, false, false), "UC 状态未知");
        assert_eq!(status_text("夸克", false, false, true), "夸克 未扫码");
        assert_eq!(status_text("百度", true, true, true), "百度 可能已失效");
        assert_eq!(status_text("夸克", true, false, true), "夸克 已扫码");
    }

    #[test]
    fn a_failing_play_counts_up_to_three_and_success_clears_it() {
        assert_eq!(failed_count(0, false), 1);
        assert_eq!(failed_count(2, false), 3);
        assert_eq!(failed_count(3, false), 3);
        assert_eq!(failed_count(3, true), 0);
        assert_eq!(failed_count(-5, false), -4);
        // Mirrors Java int arithmetic: MAX + 1 wraps to MIN, and min(MIN, 3) stays MIN.
        assert_eq!(failed_count(i32::MAX, false), i32::MIN);
    }

    #[test]
    fn the_saved_line_gives_way_only_to_a_scanned_first_line() {
        assert!(entry_uses_first(true, false, false, false));
        assert!(entry_uses_first(false, true, false, true));
        assert!(!entry_uses_first(false, true, true, true));
        assert!(!entry_uses_first(false, true, false, false));
        assert!(!entry_uses_first(false, false, false, true));
    }
}
