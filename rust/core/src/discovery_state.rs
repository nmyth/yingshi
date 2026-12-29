//! Douban discovery filter state: per-tab defaults, declared-choice selection, the tab-5
//! type/form exclusivity rules, content-free serialization and validated restore.

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Groups {
    #[serde(default)]
    pub tab: i32,
    #[serde(default)]
    pub groups: Vec<Group>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub options: Vec<OptionItem>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OptionItem {
    #[serde(default)]
    pub value: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectResult {
    pub changed: bool,
    pub values: IndexMap<String, String>,
}

fn text(value: Option<&Value>) -> Option<String> {
    match value? {
        Value::String(text) => Some(text.trim().to_string()),
        _ => None,
    }
}

fn group<'a>(groups: &'a Groups, key: &str) -> Option<&'a Group> {
    groups.groups.iter().find(|group| group.key == key)
}

fn contains(group: &Group, value: &str) -> bool {
    group.options.iter().any(|option| option.value == value)
}

pub fn new_state(groups: &Groups) -> IndexMap<String, String> {
    groups
        .groups
        .iter()
        .filter_map(|group| {
            group
                .options
                .first()
                .map(|option| (group.key.clone(), option.value.clone()))
        })
        .collect()
}

pub fn select(
    groups: &Groups,
    values: &mut IndexMap<String, String>,
    key: &str,
    value: &str,
) -> bool {
    let Some(found) = group(groups, key) else {
        return false;
    };
    if !contains(found, value) {
        return false;
    }
    let previous = values.clone();
    values.insert(key.to_string(), value.to_string());
    if groups.tab == 5 {
        if key == "tv_form" && !value.is_empty() {
            values.insert("type".to_string(), "电视剧".to_string());
            values.insert("show_form".to_string(), String::new());
        } else if key == "show_form" && !value.is_empty() {
            values.insert("type".to_string(), "综艺".to_string());
            values.insert("tv_form".to_string(), String::new());
        } else if key == "type" {
            if value != "电视剧" {
                values.insert("tv_form".to_string(), String::new());
            }
            if value != "综艺" {
                values.insert("show_form".to_string(), String::new());
            }
        }
    }
    previous != *values
}

pub fn serialize(values: &IndexMap<String, String>) -> String {
    let mut object = Map::new();
    for (key, value) in values {
        if key != "content" {
            object.insert(key.clone(), Value::String(value.clone()));
        }
    }
    Value::Object(object).to_string()
}

pub fn restore(groups: &Groups, values: &mut IndexMap<String, String>, saved: &str) {
    if let Some(content) = values.get_mut("content") {
        content.clear();
    }
    if saved.is_empty() {
        return;
    }
    let Ok(Value::Object(json)) = serde_json::from_str(saved) else {
        return;
    };
    for group in &groups.groups {
        if group.key == "content" {
            continue;
        }
        let Some(restored) = text(json.get(&group.key)) else {
            continue;
        };
        if contains(group, &restored) {
            values.insert(group.key.clone(), restored);
        }
    }
    if groups.tab == 5 {
        if values.get("type").map(String::as_str) != Some("电视剧") {
            values.insert("tv_form".to_string(), String::new());
        }
        if values.get("type").map(String::as_str) != Some("综艺") {
            values.insert("show_form".to_string(), String::new());
        }
    }
}

fn values_from_json(json: &str) -> Result<IndexMap<String, String>, String> {
    serde_json::from_str(json).map_err(|error| error.to_string())
}

pub fn new_state_json(groups_json: &str) -> Result<String, String> {
    let groups: Groups = serde_json::from_str(groups_json).map_err(|error| error.to_string())?;
    serde_json::to_string(&new_state(&groups)).map_err(|error| error.to_string())
}

pub fn select_json(
    groups_json: &str,
    values_json: &str,
    key: &str,
    value: &str,
) -> Result<String, String> {
    let groups: Groups = serde_json::from_str(groups_json).map_err(|error| error.to_string())?;
    let mut values = values_from_json(values_json)?;
    let changed = select(&groups, &mut values, key, value);
    serde_json::to_string(&SelectResult { changed, values }).map_err(|error| error.to_string())
}

pub fn restore_json(groups_json: &str, values_json: &str, saved: &str) -> Result<String, String> {
    let groups: Groups = serde_json::from_str(groups_json).map_err(|error| error.to_string())?;
    let mut values = values_from_json(values_json)?;
    restore(&groups, &mut values, saved);
    serde_json::to_string(&values).map_err(|error| error.to_string())
}

pub fn serialize_json(values_json: &str) -> Result<String, String> {
    let values = values_from_json(values_json)?;
    Ok(serialize(&values))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(key: &str, values: &[&str]) -> Group {
        Group {
            key: key.to_string(),
            options: values
                .iter()
                .map(|value| OptionItem {
                    value: value.to_string(),
                })
                .collect(),
        }
    }

    fn tv_groups() -> Groups {
        Groups {
            tab: 5,
            groups: vec![
                group("content", &["", "18+"]),
                group("type", &["", "电视剧", "综艺"]),
                group("tv_form", &["", "喜剧", "悬疑"]),
                group("show_form", &["", "真人秀"]),
                group("region", &["", "华语"]),
            ],
        }
    }

    #[test]
    fn defaults_are_each_group_first_value() {
        let values = new_state(&tv_groups());
        assert_eq!(
            vec![
                ("content", ""),
                ("type", ""),
                ("tv_form", ""),
                ("show_form", ""),
                ("region", "")
            ],
            values
                .iter()
                .map(|(key, value)| (key.as_str(), value.as_str()))
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn a_declared_choice_is_the_only_accepted_select() {
        let groups = tv_groups();
        let mut values = new_state(&groups);
        assert!(!select(&groups, &mut values, "type", "动画"));
        assert!(!select(&groups, &mut values, "missing", ""));
        assert!(select(&groups, &mut values, "region", "华语"));
        assert!(!select(&groups, &mut values, "region", "华语"));
    }

    #[test]
    fn a_tv_form_choice_owns_the_type_and_clears_the_show_form() {
        let groups = tv_groups();
        let mut values = new_state(&groups);
        select(&groups, &mut values, "show_form", "真人秀");
        assert_eq!(Some("综艺"), values.get("type").map(String::as_str));
        assert!(select(&groups, &mut values, "tv_form", "喜剧"));
        assert_eq!(Some("电视剧"), values.get("type").map(String::as_str));
        assert_eq!(Some(""), values.get("show_form").map(String::as_str));
    }

    #[test]
    fn a_type_choice_clears_the_competing_form_only() {
        let groups = tv_groups();
        let mut values = new_state(&groups);
        select(&groups, &mut values, "tv_form", "喜剧");
        assert!(select(&groups, &mut values, "type", "综艺"));
        assert_eq!(Some(""), values.get("tv_form").map(String::as_str));
        assert_eq!(Some(""), values.get("show_form").map(String::as_str));
    }

    #[test]
    fn serialization_never_persists_the_temporary_content_choice() {
        let groups = tv_groups();
        let mut values = new_state(&groups);
        select(&groups, &mut values, "content", "18+");
        let saved = serialize(&values);
        assert!(!saved.contains("content"));
        assert!(saved.contains("\"region\":\"\""));
    }

    #[test]
    fn restore_requires_declared_string_values_and_trims_them() {
        let groups = tv_groups();
        let mut values = new_state(&groups);
        select(&groups, &mut values, "content", "18+");
        restore(
            &groups,
            &mut values,
            "{\"type\":\" 电视剧 \",\"region\":\"火星\",\"tv_form\":5,\"show_form\":\" 真人秀 \"}",
        );
        assert_eq!(Some(""), values.get("content").map(String::as_str));
        assert_eq!(Some("电视剧"), values.get("type").map(String::as_str));
        assert_eq!(Some(""), values.get("region").map(String::as_str));
        assert_eq!(Some(""), values.get("show_form").map(String::as_str));
    }

    #[test]
    fn a_restored_tv_combo_cannot_keep_two_competing_forms() {
        let groups = tv_groups();
        let mut values = new_state(&groups);
        restore(
            &groups,
            &mut values,
            "{\"type\":\"电视剧\",\"show_form\":\"真人秀\",\"tv_form\":\"喜剧\"}",
        );
        assert_eq!(Some("喜剧"), values.get("tv_form").map(String::as_str));
        assert_eq!(Some(""), values.get("show_form").map(String::as_str));
    }

    #[test]
    fn damaged_saved_json_keeps_the_defaults() {
        let groups = tv_groups();
        let mut values = new_state(&groups);
        restore(&groups, &mut values, "not json");
        restore(&groups, &mut values, "[]");
        assert_eq!("", values.get("type").map(String::as_str).unwrap());
    }
}
