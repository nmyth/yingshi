//! Douban response normalization: item-list discovery, wrapper unwrapping, subject discriminators,
//! adult-metadata gating, cover/rating/year cleanup and the raw paging evidence.

use crate::content_gate;
use regex::Regex;
use serde::Serialize;
use serde_json::Value;
use std::collections::HashSet;
use std::sync::OnceLock;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Page {
    pub entries: Vec<Entry>,
    pub total: i32,
    pub raw_count: i32,
    pub raw_ids: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub id: String,
    pub title: String,
    pub cover: String,
    pub score: String,
    pub remarks: String,
    pub year: String,
}

fn subject_uri() -> &'static Regex {
    static URI: OnceLock<Regex> = OnceLock::new();
    URI.get_or_init(|| {
        Regex::new(r"^douban://douban\.com/(?:movie|tv|show)/\d+(?:[/?#].*)?$").unwrap()
    })
}

fn year_prefix() -> &'static Regex {
    static YEAR: OnceLock<Regex> = OnceLock::new();
    YEAR.get_or_init(|| Regex::new(r"^\d{4}(?:\s|/)").unwrap())
}

fn text(object: &Value, key: &str) -> String {
    let Some(value) = object.get(key) else {
        return String::new();
    };
    match value {
        Value::String(text) => text.trim().to_string(),
        Value::Number(number) => number.to_string(),
        _ => String::new(),
    }
}

fn integer(value: Option<&Value>, fallback: i32) -> i32 {
    let Some(value) = value else {
        return fallback;
    };
    match value {
        Value::Number(number) => number
            .as_i64()
            .map(|value| value.max(-1).min(i32::MAX as i64) as i32)
            .or_else(|| number.as_f64().map(|value| value as i32))
            .unwrap_or(fallback),
        Value::String(text) => text
            .parse::<i32>()
            .map(|value| value.max(-1))
            .unwrap_or(fallback),
        _ => fallback,
    }
}

fn first(left: String, right: String) -> String {
    if left.is_empty() {
        right
    } else {
        left
    }
}

fn is_subject(object: &Value) -> bool {
    let kind = text(object, "type");
    let card = text(object, "card");
    let uri = text(object, "uri");
    if !kind.is_empty() && !matches!(kind.as_str(), "movie" | "tv" | "show") {
        return false;
    }
    if !card.is_empty() && card != "subject" {
        return false;
    }
    if !uri.is_empty() && !subject_uri().is_match(&uri) {
        return false;
    }
    true
}

pub fn score(value: &str) -> String {
    let Ok(parsed) = value.parse::<f64>() else {
        return String::new();
    };
    if !parsed.is_finite() || parsed <= 0.0 || parsed > 10.0 {
        return String::new();
    }
    let rendered = format!("{}", parsed);
    if rendered.contains('.') {
        rendered
    } else {
        format!("{}.0", rendered)
    }
}

fn array_of(root: &Value) -> Option<&Vec<Value>> {
    match root {
        Value::Array(array) => Some(array),
        Value::Object(object) => {
            for name in ["subjects", "items", "subject_collection_items", "data"] {
                if let Some(Value::Array(array)) = object.get(name) {
                    return Some(array);
                }
            }
            None
        }
        _ => None,
    }
}

pub fn parse(body: &str) -> Result<Page, String> {
    let root: Value = serde_json::from_str(body).map_err(|error| error.to_string())?;
    let Some(array) = array_of(&root) else {
        return Err("Discovery response has no item list".to_string());
    };
    let total = match &root {
        Value::Object(object) => integer(object.get("total"), -1),
        _ => -1,
    };
    let mut entries = Vec::new();
    let mut seen = HashSet::new();
    for element in array {
        if !element.is_object() {
            continue;
        }
        let mut object = element;
        if content_gate::is_adult_metadata(object) {
            continue;
        }
        let unwrapped;
        if let Some(Value::Object(inner)) = object.get("subject") {
            unwrapped = Value::Object(inner.clone());
            object = &unwrapped;
        }
        if content_gate::is_adult_metadata(object) || !is_subject(object) {
            continue;
        }
        let id = text(object, "id");
        let title = text(object, "title");
        if id.is_empty() || title.is_empty() || !seen.insert(id.clone()) {
            continue;
        }
        let mut cover = first(text(object, "cover"), text(object, "cover_url"));
        if cover.is_empty() {
            if let Some(Value::Object(pic)) = object.get("pic") {
                cover = first(
                    text(&Value::Object(pic.clone()), "normal"),
                    text(&Value::Object(pic.clone()), "large"),
                );
            }
        }
        if cover.is_empty() {
            cover = text(object, "image");
        }
        if cover.starts_with("//") {
            cover = format!("https:{}", cover);
        }
        if !cover.starts_with("https://") && !cover.starts_with("http://") {
            cover.clear();
        }
        let mut rate = text(object, "rate");
        if rate.is_empty() {
            if let Some(Value::Object(rating)) = object.get("rating") {
                rate = text(&Value::Object(rating.clone()), "value");
            }
        }
        let mut year = text(object, "year");
        if year.is_empty() {
            let subtitle = text(object, "card_subtitle");
            if year_prefix().is_match(&subtitle) {
                year = subtitle[..4].to_string();
            }
        }
        entries.push(Entry {
            id,
            title,
            cover,
            score: score(&rate),
            remarks: text(object, "episodes_info"),
            year,
        });
    }
    let mut raw_ids = Vec::with_capacity(array.len());
    for element in array {
        let raw = match element.get("subject") {
            Some(Value::Object(_)) => &element["subject"],
            _ => element,
        };
        let id = if raw.is_object() {
            text(raw, "id")
        } else {
            String::new()
        };
        raw_ids.push(id);
    }
    Ok(Page {
        entries,
        total,
        raw_count: array.len() as i32,
        raw_ids,
    })
}

pub fn parse_json(body: &str) -> Result<String, String> {
    serde_json::to_string(&parse(body)?).map_err(|error| error.to_string())
}

pub fn has_more(total: i32, raw_count: i32, start: i32, page_size: i32) -> bool {
    raw_count > 0
        && (if total >= 0 {
            start + raw_count < total
        } else {
            raw_count >= page_size
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: &str, title: &str) -> Entry {
        Entry {
            id: id.to_string(),
            title: title.to_string(),
            ..Entry::default()
        }
    }

    #[test]
    fn score_normalization_matches_the_java_big_decimal_rules() {
        assert_eq!("8.5", score("8.5"));
        assert_eq!("9.0", score("9"));
        assert_eq!("6.2", score("6.20"));
        assert_eq!("10.0", score("10"));
        assert_eq!("", score("0"));
        assert_eq!("", score("-1"));
        assert_eq!("", score("11"));
        assert_eq!("", score(""));
        assert_eq!("", score("abc"));
    }

    #[test]
    fn search_and_chart_shapes_keep_their_rating_and_year() {
        let search = parse(
            r#"{"subjects":[{"id":"1","title":"标题","cover":"https://example.com/1.jpg","rate":"8.5","episodes_info":"12集全"}]}"#,
        )
        .unwrap();
        assert_eq!("8.5", search.entries[0].score);
        assert_eq!("12集全", search.entries[0].remarks);
        let chart = parse(
            r#"{"total":250,"subject_collection_items":[{"id":2,"title":"电影","rank":1,"rating":{"value":9},"pic":{"normal":"https://example.com/2.jpg"},"card_subtitle":"1994 / 美国 / 剧情"}]}"#,
        )
        .unwrap();
        assert_eq!("9.0", chart.entries[0].score);
        assert_eq!("1994", chart.entries[0].year);
        assert_eq!("", chart.entries[0].remarks);
        assert!(has_more(chart.total, chart.raw_count, 0, 20));
    }

    #[test]
    fn malformed_rows_and_duplicate_ids_are_skipped_but_raw_count_is_kept() {
        let page = parse(
            r#"{"total":6,"items":[null,1,{"id":"1","title":"A","rate":{}},{"id":"1","title":"Duplicate"},{"id":"2","title":{}},{"subject":{"id":"3","title":"C","cover":"javascript:bad","rating":{"value":11}}}]}"#,
        )
        .unwrap();
        assert_eq!(6, page.raw_count);
        assert_eq!(vec![entry("1", "A"), entry("3", "C")], page.entries);
        assert_eq!("", page.entries[1].cover);
        assert_eq!("", page.entries[1].score);
        assert!(!has_more(page.total, page.raw_count, 0, 20));
    }

    #[test]
    fn chart_promos_and_non_subject_discriminators_are_rejected() {
        let page = parse(
            r#"{"total":501,"items":[
                {"id":"movie_comedy","title":"高分经典喜剧片榜","type":"chart","card":"chart","item_type":"movie","uri":"douban://douban.com/subject_collection/movie_comedy?type=rank"},
                {"id":"36452545","title":"功夫女足","type":"movie","card":"subject","uri":"douban://douban.com/movie/36452545","rating":{"value":6.2}},
                {"id":"37817080","title":"花儿与少年 第八季","type":"tv","card":"subject","uri":"douban://douban.com/tv/37817080"}]}"#,
        )
        .unwrap();
        assert_eq!(
            vec!["功夫女足", "花儿与少年 第八季"],
            page.entries
                .iter()
                .map(|entry| entry.title.as_str())
                .collect::<Vec<_>>()
        );
        assert_eq!("6.2", page.entries[0].score);
        assert_eq!(3, page.raw_count);
        assert!(has_more(page.total, page.raw_count, 0, 20));
    }

    #[test]
    fn adult_wrappers_subjects_and_subtitles_are_dropped() {
        let page = parse(
            r#"{"total":5,"items":[
                {"genres":["情色"],"subject":{"id":"1","title":"wrapper gate","type":"movie"}},
                {"subject":{"id":"2","title":"subject gate","type":"tv","adult":true}},
                {"id":"3","title":"subtitle gate","card_subtitle":"2025 / 美国 / 情色"},
                {"id":"4","title":"normal","genres":["爱情","剧情"],"rating":{"value":8.8}},
                {"id":"18","title":"adult words in plot are not metadata","intro":"成人教育","rating":{"value":9}}]}"#,
        )
        .unwrap();
        assert_eq!(
            vec!["4", "18"],
            page.entries
                .iter()
                .map(|entry| entry.id.as_str())
                .collect::<Vec<_>>()
        );
        assert_eq!(5, page.raw_count);
        assert_eq!(5, page.total);
    }

    #[test]
    fn a_fully_filtered_page_keeps_paging_progress() {
        let page =
            parse(r#"{"total":100,"items":[{"id":"1","title":"restricted","tags":["R18"]}]}"#)
                .unwrap();
        assert!(page.entries.is_empty());
        assert_eq!(1, page.raw_count);
        assert!(has_more(page.total, page.raw_count, 0, 20));
    }

    #[test]
    fn empty_success_is_valid_but_missing_lists_and_html_are_not() {
        assert!(parse(r#"{"items":[]}"#).unwrap().entries.is_empty());
        assert!(!has_more(100, 0, 0, 20));
        for payload in [
            r#"{"msg":"blocked"}"#,
            r#"{"items":null}"#,
            "<html>blocked</html>",
            "null",
        ] {
            assert!(parse(payload).is_err(), "{}", payload);
        }
    }

    #[test]
    fn cover_fallbacks_and_raw_ids_follow_the_java_order() {
        let page = parse(
            r#"{"items":[
                {"id":"1","title":"a","cover":"//img/1.jpg"},
                {"id":"2","title":"b","pic":{"large":"https://img/2.jpg"}},
                {"id":"3","title":"c","image":"http://img/3.jpg","uri":"douban://douban.com/movie/3"},
                {"title":"no id"},
                7]}"#,
        )
        .unwrap();
        assert_eq!("https://img/1.jpg", page.entries[0].cover);
        assert_eq!("https://img/2.jpg", page.entries[1].cover);
        assert_eq!("http://img/3.jpg", page.entries[2].cover);
        assert_eq!(vec!["1", "2", "3", "", ""], page.raw_ids);
        assert_eq!(5, page.raw_count);
    }

    #[test]
    fn has_more_uses_total_when_present_and_page_size_otherwise() {
        assert!(has_more(25, 20, 0, 20));
        assert!(!has_more(25, 20, 10, 20));
        assert!(has_more(-1, 20, 0, 20));
        assert!(!has_more(-1, 19, 0, 20));
        assert!(!has_more(100, 0, 0, 20));
    }
}
