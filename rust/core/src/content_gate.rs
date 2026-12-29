//! Explicit adult/age metadata only: names, plot text and performers are never age labels. Owns
//! the restricted-label regex, the audience-word exclusions, the movie/TV/variety families and
//! the recursive metadata walk. Gson and the catalog request stay on Android.

use regex::Regex;
use serde_json::Value;
use std::sync::OnceLock;

const METADATA: [&str; 27] = [
    "tag",
    "tags",
    "genre",
    "genres",
    "category",
    "categories",
    "type",
    "typename",
    "vodtype",
    "vodtypename",
    "vodclass",
    "vodtag",
    "vodtags",
    "class",
    "contenttype",
    "classification",
    "contentrating",
    "agerating",
    "agelimit",
    "ageclassification",
    "certification",
    "rated",
    "cardsubtitle",
    "vodage",
    "vodrating",
    "vodcontentrating",
    "vodagerating",
];
const FLAGS: [&str; 5] = [
    "adult",
    "isadult",
    "adultcontent",
    "isadultcontent",
    "vodadult",
];
const AGE: [&str; 8] = [
    "agerating",
    "agelimit",
    "ageclassification",
    "contentrating",
    "vodage",
    "vodrating",
    "vodcontentrating",
    "vodagerating",
];

fn adult_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(
            r"(?i)18\s*\+|(?:^|[^a-z0-9])(?:r[- ]?18\+?|xxx|porn(?:ographic)?|hentai|adult|nc[- ]?17)(?:$|[^a-z0-9])|成人(?:向|片|電影|电影|視頻|视频|影視|影视|頻道|频道|專區|专区|內容|内容)?|情色|色情|倫理|伦理|限制[級级]",
        )
        .unwrap()
    })
}

fn education_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(r"成人(?:教育|高考|考试|考試|培训|培訓|学校|學校|学习|學習|礼|禮)").unwrap()
    })
}

fn adult_education_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| Regex::new(r"(?i)adult\s+(?:education|learning|training)").unwrap())
}

fn genre_movie_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(
            r"(?i).*(?:动作|動作|喜剧|喜劇|爱情|愛情|科幻|动画|動畫|悬疑|懸疑|犯罪|惊悚|驚悚|冒险|冒險|音乐|音樂|历史|歷史|奇幻|恐怖|战争|戰爭|传记|傳記|歌舞|武侠|武俠|灾难|災難|西部|剧情|劇情|纪录|紀錄|伦理|倫理|情色|色情|成人|限制级|限制級)片.*",
        )
        .unwrap()
    })
}

fn english_movie_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(r"(?i).*(?:^|[^a-z])(?:movie|movies|film|films|cinema)(?:$|[^a-z]).*").unwrap()
    })
}

fn region_tv_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(r".*(?:国产|國產|大陆|大陸|港台|香港|台湾|台灣|欧美|歐美|韩|韓|日|泰|港|台|美|英)[剧劇].*")
            .unwrap()
    })
}

fn english_tv_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(r"(?i).*(?:^|[^a-z])(?:tv|television|drama|series|serial)(?:$|[^a-z]).*")
            .unwrap()
    })
}

fn variety_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN
        .get_or_init(|| Regex::new(r"(?i).*(?:^|[^a-z])(?:variety|shows?)(?:$|[^a-z]).*").unwrap())
}

fn age_label_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(r"^(?:年龄|年齡|年龄分级|年齡分級|年龄限制|年齡限制|内容分级|內容分級)$")
            .unwrap()
    })
}

fn age_value_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| Regex::new(r"^(?:18|19|20|21)(?:岁|歲)?$").unwrap())
}

fn normalize(label: &str) -> String {
    label.trim().to_lowercase()
}

fn normalize_key(label: &str) -> String {
    normalize(label).replace(|c: char| matches!(c, '_' | '-' | ' '), "")
}

/// Any explicit restricted label, after removing audience-only education phrases.
pub fn is_adult(values: &[String]) -> bool {
    for value in values {
        let without_education = education_pattern().replace_all(value, "");
        let cleaned = adult_education_pattern().replace_all(&without_education, "");
        if adult_pattern().is_match(&cleaned.to_lowercase()) {
            return true;
        }
    }
    false
}

/// Numeric ages count only in a declared age/content-rating facet, never a review score.
pub fn is_adult_age_choice(key: &str, label: &str, values: &[String]) -> bool {
    let key = normalize_key(key);
    let label = normalize_key(label);
    let age_facet = AGE.contains(&key.as_str())
        || AGE.contains(&label.as_str())
        || age_label_pattern().is_match(&label);
    if !age_facet {
        return false;
    }
    values
        .iter()
        .any(|value| age_value_pattern().is_match(value.trim()))
}

pub fn is_television(label: &str) -> bool {
    let value = normalize(label);
    if value == "电视"
        || value == "電視"
        || value.contains("电视剧")
        || value.contains("電視劇")
        || value.contains("剧集")
        || value.contains("劇集")
        || value.contains("连续剧")
        || value.contains("連續劇")
        || value.contains("短剧")
        || value.contains("短劇")
    {
        return true;
    }
    region_tv_pattern().is_match(&value) || english_tv_pattern().is_match(&value)
}

pub fn is_variety(label: &str) -> bool {
    let value = normalize(label);
    value.contains("综艺") || value.contains("綜藝") || variety_pattern().is_match(&value)
}

pub fn is_movie(label: &str) -> bool {
    let value = normalize(label);
    if is_television(&value) || is_variety(&value) {
        return false;
    }
    if value.contains("电影") || value.contains("電影") || value.contains("影片") {
        return true;
    }
    genre_movie_pattern().is_match(&value) || english_movie_pattern().is_match(&value)
}

fn primitive_text(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(flag) => Some(flag.to_string()),
        _ => None,
    }
}

fn flag(value: &Value) -> bool {
    let Some(text) = primitive_text(value) else {
        return false;
    };
    text.eq_ignore_ascii_case("true") || text == "1" || is_adult(&[text])
}

fn explicit(value: &Value, age: bool) -> bool {
    match value {
        Value::Null => false,
        Value::Array(items) => items.iter().any(|item| explicit(item, age)),
        Value::Object(object) => ["name", "label", "value"].iter().any(|key| {
            object
                .get(*key)
                .map(|item| explicit(item, age))
                .unwrap_or(false)
        }),
        _ => {
            let text = primitive_text(value).unwrap_or_default();
            is_adult(&[text.clone()]) || (age && age_value_pattern().is_match(text.trim()))
        }
    }
}

/// Recursive explicit metadata walk. Plot/name/performer fields are not inspected.
pub fn is_adult_metadata(value: &Value) -> bool {
    let Some(object) = value.as_object() else {
        return false;
    };
    for (key, item) in object {
        let key = normalize_key(key);
        if FLAGS.contains(&key.as_str()) && flag(item) {
            return true;
        }
        if METADATA.contains(&key.as_str()) && explicit(item, AGE.contains(&key.as_str())) {
            return true;
        }
        if ["subject", "item", "metadata"].contains(&key.as_str())
            && item.is_object()
            && is_adult_metadata(item)
        {
            return true;
        }
    }
    false
}

pub fn is_adult_metadata_json(json: &str) -> Result<bool, String> {
    let value: Value = serde_json::from_str(json).map_err(|error| error.to_string())?;
    Ok(is_adult_metadata(&value))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn explicit_restrictions_are_recognized_without_audience_words() {
        for value in [
            "18+",
            "成人",
            "成人向",
            "情色电影",
            "倫理片",
            "限制级",
            "R18",
            "XXX",
            "Adult films",
            "NC-17",
        ] {
            assert!(is_adult(&strings(&[value])), "{value}");
        }
        for value in [
            "美女",
            "成人教育",
            "成人高考",
            "成人培训",
            "成人礼",
            "Adult education",
            "Adventure",
            "剧情",
            "家庭",
        ] {
            assert!(!is_adult(&strings(&[value])), "{value}");
        }
        assert!(is_adult(&strings(&["成人教育 18+"])));
    }

    #[test]
    fn metadata_walk_ignores_plot_names_performers_and_scores() {
        let payload = r#"{"title":"成人故事","vod_content":"情色","plot":"18+","actors":["XXX"],"rating":{"value":18}}"#;
        assert!(!is_adult_metadata_json(payload).unwrap());
        for payload in [
            r#"{"tags":["家庭","倫理"]}"#,
            r#"{"genre":{"name":"情色"}}"#,
            r#"{"subject":{"type_name":"成人电影"}}"#,
            r#"{"is_adult":true}"#,
            r#"{"age_rating":18}"#,
            r#"{"card_subtitle":"2024 / 韩国 / 情色"}"#,
            r#"{"content_rating":"R18"}"#,
            r#"{"vod_age":18}"#,
            r#"{"vod_adult":1}"#,
            r#"{"vod_rating":"限制级"}"#,
        ] {
            assert!(is_adult_metadata_json(payload).unwrap(), "{payload}");
        }
        assert!(!is_adult_metadata_json(
            r#"{"is_adult":false,"genres":["成人教育"],"age_rating":12}"#
        )
        .unwrap());
    }

    #[test]
    fn catalog_kinds_and_genre_movie_labels_stay_distinct() {
        for label in [
            "电影",
            "动作片",
            "喜劇片",
            "伦理片",
            "情色片",
            "色情片",
            "成人片",
            "限制級片",
            "Movie",
            "Films",
        ] {
            assert!(is_movie(label), "{label}");
        }
        for label in [
            "国产剧",
            "韩剧",
            "电视剧",
            "TV series",
            "短剧",
            "國產劇",
            "韓劇",
            "港劇",
            "日劇",
            "歐美劇",
        ] {
            assert!(is_television(label), "{label}");
            assert!(!is_movie(label), "{label}");
        }
        assert!(is_variety("综艺"));
        assert!(is_variety("Variety shows"));
        assert!(!is_movie("视频"));
        assert!(!is_movie("成人"));
        assert!(!is_movie("伦理"));
        assert!(!is_television("成人"));
    }

    #[test]
    fn numeric_age_needs_a_declared_age_facet() {
        assert!(is_adult_age_choice(
            "age_rating",
            "",
            &strings(&["18", "opaque"])
        ));
        assert!(is_adult_age_choice(
            "opaque",
            "年龄分级",
            &strings(&["18岁", "opaque"])
        ));
        assert!(is_adult_age_choice(
            "content-rating",
            "",
            &strings(&["opaque", "18"])
        ));
        assert!(!is_adult_age_choice(
            "rating",
            "评分",
            &strings(&["18", "18"])
        ));
        assert!(!is_adult_age_choice(
            "opaque",
            "类型",
            &strings(&["18", "18"])
        ));
        assert!(!is_adult_age_choice(
            "year",
            "年代",
            &strings(&["18", "18"])
        ));
        assert!(!is_adult_age_choice(
            "age_rating",
            "年龄",
            &strings(&["12", "opaque"])
        ));
        assert!(
            !is_adult_metadata_json(r#"{"type_id":18,"rating":18,"vod_score":18,"route":18}"#)
                .unwrap()
        );
    }
}
