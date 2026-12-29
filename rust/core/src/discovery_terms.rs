//! Source-filter term rules: genre aliases, region aliases, year ranges and the sort equivalents.
//! The planner uses these comparisons when it turns a saved selection into a source query.

use regex::Regex;
use std::sync::OnceLock;

fn split_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| Regex::new(r"[,，/|;；\s]+").unwrap())
}

fn suffix_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| Regex::new(r"(?:电影|電影|电视剧|剧集|片|类|類)$").unwrap())
}

fn decade_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| Regex::new(r"^(?:19|20)[0-9]0年代$").unwrap())
}

fn short_decade_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| Regex::new(r"^[6-9]0年代$").unwrap())
}

fn sort_pattern(kind: &str) -> Option<&'static Regex> {
    static HEAT: OnceLock<Regex> = OnceLock::new();
    static TIME: OnceLock<Regex> = OnceLock::new();
    static SCORE: OnceLock<Regex> = OnceLock::new();
    match kind {
        "U" => {
            Some(HEAT.get_or_init(|| {
                Regex::new(r".*(?:热|熱門|人气|人氣|推荐|推薦|默认|默認).*").unwrap()
            }))
        }
        "T" | "R" => {
            Some(TIME.get_or_init(|| Regex::new(r".*(?:时间|時間|最新|上映|首播|首映).*").unwrap()))
        }
        "S" => Some(SCORE.get_or_init(|| Regex::new(r".*(?:评分|評分|分数|分數|高分).*").unwrap())),
        _ => None,
    }
}

pub fn normalized(value: &str) -> String {
    value
        .trim()
        .to_lowercase()
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '_' && *c != '-')
        .collect()
}

/// Canonical genre after traditional-to-simple aliases and trailing media words.
pub fn genre(value: &str) -> String {
    let mut text = value
        .replace("動作", "动作")
        .replace("喜劇", "喜剧")
        .replace("愛情", "爱情")
        .replace("動畫", "动画")
        .replace("懸疑", "悬疑")
        .replace("驚悚", "惊悚")
        .replace("冒險", "冒险")
        .replace("歷史", "历史")
        .replace("戰爭", "战争")
        .replace("紀錄", "纪录")
        .replace("劇情", "剧情")
        .replace("電視劇", "电视剧")
        .replace("綜藝", "综艺")
        .replace("古裝", "古装");
    text = suffix_pattern().replace(&text, "").to_string();
    for suffix in ["剧", "劇"] {
        if text.ends_with(suffix) {
            let head = &text[..text.len() - suffix.len()];
            if !head.ends_with('喜') {
                text = head.to_string();
            }
        }
    }
    match text.as_str() {
        "comedy" => "喜剧",
        "action" => "动作",
        "romance" => "爱情",
        "sciencefiction" | "scifi" => "科幻",
        "animation" | "animated" => "动画",
        "mystery" | "suspense" => "悬疑",
        "crime" => "犯罪",
        "thriller" => "惊悚",
        "adventure" => "冒险",
        "horror" => "恐怖",
        "history" | "historical" => "历史",
        "war" => "战争",
        "fantasy" => "奇幻",
        "family" => "家庭",
        "reality" | "realityshow" => "真人秀",
        "talkshow" => "脱口秀",
        "music" => "音乐",
        _ => return text,
    }
    .to_string()
}

pub fn text_equivalent(left: &str, right: &str) -> bool {
    let left = normalized(left);
    !left.is_empty() && genre(&left) == genre(&normalized(right))
}

/// The selected term equals a whole label or one of its comma/slash parts.
pub fn matches_text(selected: &str, labels: &[String]) -> bool {
    for label in labels {
        if text_equivalent(selected, label) {
            return true;
        }
        let cleaned = label.trim();
        if split_pattern()
            .split(cleaned)
            .any(|part| !part.is_empty() && text_equivalent(selected, part))
        {
            return true;
        }
    }
    false
}

const GENRES: [&str; 24] = [
    "喜剧",
    "爱情",
    "动作",
    "科幻",
    "动画",
    "悬疑",
    "犯罪",
    "惊悚",
    "冒险",
    "音乐",
    "历史",
    "奇幻",
    "恐怖",
    "战争",
    "传记",
    "歌舞",
    "武侠",
    "灾难",
    "西部",
    "剧情",
    "古装",
    "家庭",
    "真人秀",
    "脱口秀",
];

pub fn has_genre(labels: &[String]) -> bool {
    labels.iter().any(|label| {
        split_pattern()
            .split(label.trim())
            .any(|part| !part.is_empty() && GENRES.contains(&genre(&normalized(part)).as_str()))
    })
}

pub fn region(label: &str) -> String {
    match normalized(label).as_str() {
        "大陆" | "大陸" | "中国" | "中國" | "中国大陆" | "中國大陸" | "内地" | "內地" | "国产"
        | "國產" | "国产剧" | "國產劇" | "china" | "cn" => "中国大陆",
        "香港" | "中国香港" | "中國香港" | "港剧" | "港劇" | "hongkong" | "hk" => {
            "中国香港"
        }
        "台湾" | "台灣" | "中国台湾" | "中國台灣" | "台剧" | "台劇" | "taiwan" | "tw" => {
            "中国台湾"
        }
        "韩国" | "韓國" | "韩剧" | "韓劇" | "korea" | "southkorea" | "kr" => "韩国",
        "日本" | "日剧" | "日劇" | "japan" | "jp" => "日本",
        "美国" | "美國" | "美剧" | "美劇" | "usa" | "unitedstates" | "us" => "美国",
        "英国" | "英國" | "英剧" | "英劇" | "uk" | "unitedkingdom" => "英国",
        "华语" | "華語" | "港台" => "华语",
        "欧美" | "歐美" | "欧美剧" | "歐美劇" => "欧美",
        "海外" | "国外" | "國外" => "国外",
        other => return other.to_string(),
    }
    .to_string()
}

pub fn region_equivalent(left: &str, right: &str) -> bool {
    let left = region(left);
    !left.is_empty() && left == region(right)
}

pub fn region_matches(selected: &str, metadata: &str) -> bool {
    if metadata.trim().is_empty() {
        return false;
    }
    let wanted = region(selected);
    split_pattern().split(metadata.trim()).any(|part| {
        if part.is_empty() {
            return false;
        }
        let value = region(part);
        wanted == value
            || (wanted == "华语" && ["中国大陆", "中国香港", "中国台湾"].contains(&value.as_str()))
            || (wanted == "欧美"
                && [
                    "美国",
                    "英国",
                    "法国",
                    "德国",
                    "意大利",
                    "西班牙",
                    "俄罗斯",
                    "加拿大",
                ]
                .contains(&value.as_str()))
            || (wanted == "国外"
                && !value.is_empty()
                && !["华语", "中国大陆", "中国香港", "中国台湾"].contains(&value.as_str()))
    })
}

pub fn category_region(name: &str) -> String {
    for prefix in [
        "国产", "國產", "大陆", "大陸", "欧美", "歐美", "韩", "韓", "日", "港", "台", "美", "英",
    ] {
        if name.starts_with(prefix) && crate::content_gate::is_television(name) {
            let normalized_prefix = prefix
                .replace("國產", "国产")
                .replace("大陸", "大陆")
                .replace("歐美", "欧美")
                .replace('韓', "韩");
            return region(&format!("{normalized_prefix}剧"));
        }
    }
    String::new()
}

pub fn exact_year(label: &str) -> i32 {
    let value = label.trim();
    let value = value.strip_suffix('年').unwrap_or(value);
    if value.len() == 4
        && value.bytes().all(|byte| byte.is_ascii_digit())
        && (value.starts_with("18") || value.starts_with("19") || value.starts_with("20"))
    {
        value.parse().unwrap_or(-1)
    } else {
        -1
    }
}

/// `(start, end)` for a year, decade or "更早"; None when unsupported.
pub fn year_range(label: &str) -> Option<(i32, i32)> {
    let value = normalized(label);
    let year = exact_year(&value);
    if year >= 0 {
        return Some((year, year + 1));
    }
    if decade_pattern().is_match(&value) {
        let start = value[..4].parse().ok()?;
        return Some((start, start + 10));
    }
    if short_decade_pattern().is_match(&value) {
        let start = 1900 + value[..2].parse::<i32>().ok()?;
        return Some((start, start + 10));
    }
    if value == "更早" {
        return Some((1800, 1960));
    }
    None
}

pub fn year_equivalent(left: &str, right: &str) -> bool {
    if normalized(left) == normalized(right) {
        return true;
    }
    match (year_range(left), year_range(right)) {
        (Some(left), Some(right)) => left == right,
        _ => false,
    }
}

fn years(text: &str) -> Vec<i32> {
    let bytes = text.as_bytes();
    let mut values = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index].is_ascii_digit() {
            let start = index;
            while index < bytes.len() && bytes[index].is_ascii_digit() {
                index += 1;
            }
            if index - start == 4 {
                let run = &text[start..index];
                if run.starts_with("18") || run.starts_with("19") || run.starts_with("20") {
                    if let Ok(value) = run.parse() {
                        values.push(value);
                    }
                }
            }
        } else {
            index += 1;
        }
    }
    values
}

pub fn year_matches(selected: &str, metadata: &str) -> bool {
    let Some((start, end)) = year_range(selected) else {
        return false;
    };
    years(metadata.trim())
        .into_iter()
        .any(|year| year >= start && year < end)
}

pub fn sort_equivalent(selected: &str, label: &str, value: &str) -> bool {
    let Some(pattern) = sort_pattern(selected) else {
        return false;
    };
    if pattern.is_match(&normalized(label)) {
        return true;
    }
    let value = normalized(value);
    match selected {
        "U" => ["hits", "hit", "hot", "popularity"].contains(&value.as_str()),
        "T" | "R" => ["time", "new", "latest", "date"].contains(&value.as_str()),
        "S" => ["score", "rating", "rate"].contains(&value.as_str()),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn genres_canonicalize_traditional_and_media_suffixes() {
        assert_eq!("喜剧", genre("喜劇片"));
        assert_eq!("", genre("電視劇"));
        assert_eq!("喜剧", genre("喜剧"));
        assert!(text_equivalent("喜剧", "喜劇片"));
        assert!(!text_equivalent("", "喜剧"));
    }

    #[test]
    fn selected_terms_match_whole_labels_and_split_parts() {
        assert!(matches_text("喜剧", &labels(&["爱情,喜剧"])));
        assert!(matches_text("喜剧", &labels(&["喜剧片"])));
        assert!(!matches_text("动作", &labels(&["爱情,喜剧"])));
        assert!(has_genre(&labels(&["爱情 / 喜剧"])));
        assert!(has_genre(&labels(&["家庭"])));
        assert!(!has_genre(&labels(&["推荐"])));
    }

    #[test]
    fn regions_resolve_aliases_and_broad_scopes() {
        assert_eq!("中国大陆", region("内地"));
        assert_eq!("中国香港", region("港剧"));
        assert_eq!("韩国", region("韓劇"));
        assert!(region_equivalent("大陆", "中国大陆"));
        assert!(region_matches("华语", "中国香港"));
        assert!(region_matches("欧美", "美国, 法国"));
        assert!(region_matches("国外", "日本"));
        assert!(!region_matches("国外", "中国大陆"));
        assert!(!region_matches("韩国", ""));
    }

    #[test]
    fn years_support_single_years_decades_and_earlier() {
        assert_eq!(Some((2025, 2026)), year_range("2025"));
        assert_eq!(Some((1990, 2000)), year_range("90年代"));
        assert_eq!(Some((1990, 2000)), year_range("1990年代"));
        assert_eq!(Some((1800, 1960)), year_range("更早"));
        assert_eq!(None, year_range("最近"));
        assert!(year_matches("90年代", "1995 / 中国香港"));
        assert!(!year_matches("90年代", "2001 / 中国香港"));
        assert!(year_equivalent("2025", "2025年"));
    }

    #[test]
    fn sort_labels_and_values_map_to_the_three_orders() {
        assert!(sort_equivalent("U", "近期热度", ""));
        assert!(sort_equivalent("U", "", "hot"));
        assert!(sort_equivalent("R", "最新", ""));
        assert!(sort_equivalent("S", "评分", ""));
        assert!(!sort_equivalent("R", "评分", "score"));
        assert!(!sort_equivalent("Z", "评分", "score"));
    }

    #[test]
    fn regional_categories_carry_their_scope() {
        assert_eq!("韩国", category_region("韩剧"));
        assert_eq!("中国大陆", category_region("国产剧"));
        assert_eq!("", category_region("电影"));
    }

    #[test]
    fn exact_year_requires_four_standalone_digits() {
        assert_eq!(2024, exact_year("2024"));
        assert_eq!(2024, exact_year("2024年"));
        assert_eq!(-1, exact_year("20245"));
        assert_eq!(-1, exact_year("第2季"));
    }
}
