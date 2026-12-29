//! Search-page hot words. Douban's real-time collections and 360kan's slower rank are reduced to
//! the same `{"data":[{"title":...}]}` payload: direction marks stripped, blanks dropped, titles
//! deduplicated in order and capped at ten. OkHttp and the search page stay on Android.

use serde_json::{json, Value};
use std::collections::HashSet;

pub const LIMIT: usize = 10;

/// Removes direction marks that would break a search, then trims.
pub fn clean_title(raw: &str) -> String {
    raw.chars()
        .filter(|c| !matches!(*c, '\u{200b}'..='\u{200f}' | '\u{2060}' | '\u{feff}'))
        .collect::<String>()
        .trim()
        .to_string()
}

fn primitive(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(flag) => Some(flag.to_string()),
        _ => None,
    }
}

fn category(value: &Value) -> Option<i64> {
    match value {
        Value::Number(number) => number
            .as_i64()
            .or_else(|| number.as_f64().map(|value| value as i64)),
        Value::String(text) => text.trim().parse().ok(),
        _ => None,
    }
}

fn words(titles: &[String]) -> String {
    if titles.is_empty() {
        return String::new();
    }
    let data: Vec<Value> = titles
        .iter()
        .map(|title| json!({ "title": title }))
        .collect();
    json!({ "data": data }).to_string()
}

fn collect<'a>(
    items: impl IntoIterator<Item = &'a Value>,
    matches: impl Fn(&Value) -> bool,
) -> String {
    let mut titles = Vec::new();
    let mut seen = HashSet::new();
    for item in items {
        if titles.len() >= LIMIT {
            break;
        }
        if !item.is_object() || !matches(item) {
            continue;
        }
        let Some(title) = item.get("title").and_then(primitive) else {
            continue;
        };
        let title = clean_title(&title);
        if !title.is_empty() && seen.insert(title.clone()) {
            titles.push(title);
        }
    }
    words(&titles)
}

/// Titles of a rexxar `subject_collection` response; "" when it holds none.
pub fn from_douban(body: &str) -> Result<String, String> {
    let root: Value = serde_json::from_str(body).map_err(|error| error.to_string())?;
    if !root.is_object() {
        return Err("not a JSON object".to_string());
    }
    let items = root
        .get("subject_collection_items")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    Ok(collect(items, |_| true))
}

/// Titles of 360kan's rank for one category; "" when it holds none.
pub fn from_360(body: &str, wanted: i32) -> Result<String, String> {
    let root: Value = serde_json::from_str(body).map_err(|error| error.to_string())?;
    if !root.is_object() {
        return Err("not a JSON object".to_string());
    }
    let items = root
        .get("data")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    Ok(collect(items, |item| {
        item.get("cat").and_then(category) == Some(i64::from(wanted))
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn douban_titles_are_cleaned_deduplicated_and_bounded() {
        let mut items = String::new();
        for index in 0..14 {
            items.push_str(&format!(",{{\"title\":\"剧{index}\"}}"));
        }
        let body = format!(
            "{{\"subject_collection_items\":[{{\"title\":\"嫁金钗\"}},{{\"title\":\"神探之痕迹\u{200e}\"}},{{\"title\":\"嫁金钗\"}},{{\"title\":\" \"}},{{\"id\":1}}{items}]}}"
        );
        assert_eq!(
            "{\"data\":[{\"title\":\"嫁金钗\"},{\"title\":\"神探之痕迹\"},{\"title\":\"剧0\"},{\"title\":\"剧1\"},{\"title\":\"剧2\"},{\"title\":\"剧3\"},{\"title\":\"剧4\"},{\"title\":\"剧5\"},{\"title\":\"剧6\"},{\"title\":\"剧7\"}]}",
            from_douban(&body).unwrap()
        );
    }

    #[test]
    fn empty_or_missing_collections_give_no_words() {
        assert_eq!(
            "",
            from_douban("{\"subject_collection_items\":[]}").unwrap()
        );
        assert_eq!("", from_douban("{\"msg\":\"rate_limit\"}").unwrap());
        assert_eq!(
            "",
            from_360("{\"data\":[{\"title\":\"战狼2\",\"cat\":1}]}", 2).unwrap()
        );
    }

    #[test]
    fn rank_360_keeps_only_the_requested_category() {
        assert_eq!(
            "{\"data\":[{\"title\":\"醒来\"}]}",
            from_360(
                "{\"data\":[{\"title\":\"战狼2\",\"cat\":1},{\"title\":\"醒来\",\"cat\":2}]}",
                2
            )
            .unwrap()
        );
        assert_eq!(
            "",
            from_360("{\"data\":[{\"title\":\"醒来\",\"cat\":\"2\"}]}", 3).unwrap()
        );
    }

    #[test]
    fn direction_marks_are_stripped_and_blanks_trimmed() {
        assert_eq!(
            "神探之痕迹",
            clean_title("\u{200b} 神探之痕迹\u{200f}\u{feff} ")
        );
        assert_eq!("", clean_title("\u{2060}  "));
        assert_eq!("剧 名", clean_title(" 剧 名 "));
    }

    #[test]
    fn numeric_titles_are_accepted_as_words() {
        assert_eq!(
            "{\"data\":[{\"title\":\"1984\"}]}",
            from_douban("{\"subject_collection_items\":[{\"title\":1984}]}").unwrap()
        );
    }

    #[test]
    fn malformed_json_is_reported_to_the_java_fallback() {
        assert!(from_douban("not json").is_err());
        assert!(from_360("[]", 1).is_err());
    }
}
