//! AiDj selection state: defaults, legal-choice selection, saved-state restore, serialization and
//! the type-only reduction. Catalog beans and the visible UI stay on Android.

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const CATEGORY: &str = "__category";

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Catalog {
    #[serde(default)]
    pub categories: Vec<Category>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub groups: Vec<Group>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub initial: String,
    #[serde(default)]
    pub options: Vec<OptionItem>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OptionItem {
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub value: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    #[serde(default)]
    pub scope: String,
    #[serde(default, rename = "category")]
    pub category_id: String,
    #[serde(default)]
    pub extend: IndexMap<String, String>,
}

fn text(value: Option<&Value>) -> Option<String> {
    match value? {
        Value::String(text) => Some(text.clone()),
        _ => None,
    }
}

fn category<'a>(catalog: &'a Catalog, id: &str) -> Option<&'a Category> {
    catalog.categories.iter().find(|category| category.id == id)
}

fn option<'a>(group: &'a Group, value: &str) -> Option<&'a OptionItem> {
    group.options.iter().find(|option| option.value == value)
}

fn default_value(group: &Group) -> String {
    if option(group, &group.initial).is_some() {
        group.initial.clone()
    } else {
        group
            .options
            .first()
            .map(|option| option.value.clone())
            .unwrap_or_default()
    }
}

fn defaults(catalog: &Catalog, category_id: &str) -> IndexMap<String, String> {
    category(catalog, category_id)
        .map(|category| {
            category
                .groups
                .iter()
                .map(|group| (group.key.clone(), default_value(group)))
                .collect()
        })
        .unwrap_or_default()
}

pub fn new_state(catalog: &Catalog, scope: &str) -> State {
    let category_id = catalog
        .categories
        .first()
        .map(|category| category.id.clone())
        .unwrap_or_default();
    State {
        scope: scope.to_string(),
        extend: defaults(catalog, &category_id),
        category_id,
    }
}

pub fn select(catalog: &Catalog, state: &mut State, key: &str, value: &str) -> bool {
    if key == CATEGORY {
        if category(catalog, value).is_none() || state.category_id == value {
            return false;
        }
        let mut compatible: IndexMap<String, (String, String)> = IndexMap::new();
        if let Some(previous) = category(catalog, &state.category_id) {
            for group in &previous.groups {
                let Some(current) = state.extend.get(&group.key) else {
                    continue;
                };
                let Some(found) = option(group, current) else {
                    continue;
                };
                compatible.insert(
                    group.key.clone(),
                    (found.value.clone(), found.label.clone()),
                );
            }
        }
        state.category_id = value.to_string();
        state.extend = defaults(catalog, &state.category_id);
        if let Some(next) = category(catalog, value) {
            for group in &next.groups {
                let Some((old_value, old_label)) = compatible.get(&group.key) else {
                    continue;
                };
                let Some(found) = option(group, old_value) else {
                    continue;
                };
                if &found.label == old_label {
                    state.extend.insert(group.key.clone(), found.value.clone());
                }
            }
        }
        return true;
    }
    let Some(category) = category(catalog, &state.category_id) else {
        return false;
    };
    let Some(group) = category.groups.iter().find(|group| group.key == key) else {
        return false;
    };
    let Some(found) = option(group, value) else {
        return false;
    };
    if state.extend.get(key) == Some(&found.value) {
        return false;
    }
    state.extend.insert(key.to_string(), found.value.clone());
    true
}

pub fn restore(catalog: &Catalog, state: &mut State, saved: &str) {
    if saved.is_empty() || state.scope.is_empty() {
        return;
    }
    let Ok(Value::Object(json)) = serde_json::from_str(saved) else {
        return;
    };
    if text(json.get("scope")).as_deref() != Some(state.scope.as_str()) {
        return;
    }
    let Some(restored) = text(json.get("category")) else {
        return;
    };
    if category(catalog, &restored).is_none() {
        return;
    }
    state.category_id = restored;
    state.extend = defaults(catalog, &state.category_id);
    if let Some(Value::Object(extend)) = json.get("extend") {
        for (key, value) in extend {
            if key == CATEGORY {
                continue;
            }
            if let Value::String(value) = value {
                select(catalog, state, key, value);
            }
        }
    }
}

pub fn serialize(state: &State) -> String {
    serde_json::to_string(state).unwrap_or_default()
}

pub fn type_only(saved: &str) -> String {
    if saved.is_empty() {
        return String::new();
    }
    let Ok(Value::Object(mut json)) = serde_json::from_str(saved) else {
        return String::new();
    };
    json.remove("extend");
    serde_json::to_string(&json).unwrap_or_default()
}

pub fn new_state_json(catalog_json: &str, scope: &str) -> Result<String, String> {
    let catalog: Catalog = serde_json::from_str(catalog_json).map_err(|error| error.to_string())?;
    Ok(serialize(&new_state(&catalog, scope)))
}

pub fn select_json(
    catalog_json: &str,
    state_json: &str,
    key: &str,
    value: &str,
) -> Result<String, String> {
    let catalog: Catalog = serde_json::from_str(catalog_json).map_err(|error| error.to_string())?;
    let mut state: State = serde_json::from_str(state_json).map_err(|error| error.to_string())?;
    let changed = select(&catalog, &mut state, key, value);
    Ok(format!(
        "{{\"changed\":{},\"state\":{}}}",
        changed,
        serialize(&state)
    ))
}

pub fn restore_json(catalog_json: &str, state_json: &str, saved: &str) -> Result<String, String> {
    let catalog: Catalog = serde_json::from_str(catalog_json).map_err(|error| error.to_string())?;
    let mut state: State = serde_json::from_str(state_json).map_err(|error| error.to_string())?;
    restore(&catalog, &mut state, saved);
    Ok(serialize(&state))
}

pub fn serialize_json(state_json: &str) -> Result<String, String> {
    let state: State = serde_json::from_str(state_json).map_err(|error| error.to_string())?;
    Ok(serialize(&state))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn option(label: &str, value: &str) -> OptionItem {
        OptionItem {
            label: label.to_string(),
            value: value.to_string(),
        }
    }

    fn group(key: &str, label: &str, initial: &str, options: Vec<OptionItem>) -> Group {
        Group {
            key: key.to_string(),
            label: label.to_string(),
            initial: initial.to_string(),
            options,
        }
    }

    fn category(id: &str, label: &str, groups: Vec<Group>) -> Category {
        Category {
            id: id.to_string(),
            label: label.to_string(),
            groups,
        }
    }

    fn catalog(categories: Vec<Category>) -> Catalog {
        Catalog { categories }
    }

    fn sort_group() -> Group {
        group(
            "sort",
            "排序",
            "",
            vec![option("默认", ""), option("最新", "online_time")],
        )
    }

    fn topic_group() -> Group {
        group(
            "topic",
            "题材",
            "",
            vec![
                option("全部", ""),
                option("玄幻", "fantasy"),
                option("求生", "native:379"),
            ],
        )
    }

    #[test]
    fn finer_topics_combine_with_latest_and_do_not_leak_into_the_other_type() {
        let ai_topic = group(
            "topic",
            "题材",
            "",
            vec![option("全部", ""), option("玄幻", "fantasy")],
        );
        let catalog = catalog(vec![
            category("comic", "AI漫剧", vec![topic_group(), sort_group()]),
            category("ai", "AI短剧", vec![ai_topic, sort_group()]),
        ]);
        let mut state = new_state(&catalog, "source");
        assert!(select(&catalog, &mut state, "sort", "online_time"));
        assert!(select(&catalog, &mut state, "topic", "native:379"));
        assert_eq!(
            Some("online_time"),
            state.extend.get("sort").map(String::as_str)
        );
        let mut restored = new_state(&catalog, "source");
        restore(&catalog, &mut restored, &serialize(&state));
        assert_eq!(
            Some("native:379"),
            restored.extend.get("topic").map(String::as_str)
        );
        assert!(select(&catalog, &mut restored, CATEGORY, "ai"));
        assert_eq!(Some(""), restored.extend.get("topic").map(String::as_str));
        assert_eq!(
            Some("online_time"),
            restored.extend.get("sort").map(String::as_str)
        );
        assert!(!select(&catalog, &mut restored, "topic", "native:379"));
    }

    #[test]
    fn type_only_keeps_the_type_and_restores_defaults() {
        let catalog = catalog(vec![
            category("comic", "AI漫剧", vec![topic_group(), sort_group()]),
            category(
                "ai",
                "AI短剧",
                vec![
                    group(
                        "topic",
                        "题材",
                        "",
                        vec![option("全部", ""), option("玄幻", "fantasy")],
                    ),
                    sort_group(),
                ],
            ),
        ]);
        let mut state = new_state(&catalog, "source");
        assert!(select(&catalog, &mut state, CATEGORY, "ai"));
        assert!(select(&catalog, &mut state, "topic", "fantasy"));
        let mut restored = new_state(&catalog, "source");
        restore(&catalog, &mut restored, &type_only(&serialize(&state)));
        assert_eq!("ai", restored.category_id);
        assert_eq!(Some(""), restored.extend.get("topic").map(String::as_str));
        assert_eq!(Some(""), restored.extend.get("sort").map(String::as_str));
        assert_eq!("", type_only("not json"));
        assert_eq!("", type_only("[]"));
        assert_eq!("", type_only(""));
    }

    #[test]
    fn latest_and_topic_are_independent_and_only_legal_values_persist() {
        let catalog = catalog(vec![category(
            "comic",
            "AI漫剧",
            vec![topic_group(), sort_group()],
        )]);
        let mut state = new_state(&catalog, "scope");
        assert!(select(&catalog, &mut state, "topic", "fantasy"));
        assert!(select(&catalog, &mut state, "sort", "online_time"));
        assert!(select(&catalog, &mut state, "topic", ""));
        assert_eq!(
            Some("online_time"),
            state.extend.get("sort").map(String::as_str)
        );
        assert!(!select(&catalog, &mut state, "sort", "unverified"));
        assert!(select(&catalog, &mut state, "sort", ""));
        assert_eq!(Some(""), state.extend.get("topic").map(String::as_str));
    }

    #[test]
    fn changing_type_keeps_only_semantically_matching_declared_choices() {
        let catalog = catalog(vec![
            category(
                "comic",
                "AI漫剧",
                vec![
                    group(
                        "topic",
                        "题材",
                        "",
                        vec![option("全部", ""), option("爱情", "romance")],
                    ),
                    group(
                        "quality",
                        "品质",
                        "all",
                        vec![option("全部", "all"), option("高清", "hd")],
                    ),
                ],
            ),
            category(
                "ai",
                "AI短剧",
                vec![group(
                    "topic",
                    "题材",
                    "",
                    vec![option("全部", ""), option("爱情", "romance")],
                )],
            ),
            category(
                "changed",
                "其他",
                vec![group(
                    "topic",
                    "题材",
                    "",
                    vec![option("全部", ""), option("名称已变", "romance")],
                )],
            ),
        ]);
        let mut state = new_state(&catalog, "scope");
        select(&catalog, &mut state, "topic", "romance");
        select(&catalog, &mut state, "quality", "hd");
        assert!(select(&catalog, &mut state, CATEGORY, "ai"));
        assert_eq!(
            Some("romance"),
            state.extend.get("topic").map(String::as_str)
        );
        assert!(!state.extend.contains_key("quality"));
        assert!(select(&catalog, &mut state, CATEGORY, "changed"));
        assert_eq!(Some(""), state.extend.get("topic").map(String::as_str));
        assert!(!select(&catalog, &mut state, CATEGORY, "made-up"));
    }

    #[test]
    fn restoration_requires_the_exact_scope_and_current_metadata_choices() {
        let catalog = catalog(vec![
            category("comic", "AI漫剧", vec![topic_group()]),
            category("ai", "AI短剧", vec![ai_topic_group()]),
        ]);
        let mut source = new_state(&catalog, "scope1");
        select(&catalog, &mut source, CATEGORY, "ai");
        select(&catalog, &mut source, "topic", "fantasy");
        let saved = serialize(&source);
        let mut restored = new_state(&catalog, "scope1");
        restore(&catalog, &mut restored, &saved);
        assert_eq!("ai", restored.category_id);
        assert_eq!(
            Some("fantasy"),
            restored.extend.get("topic").map(String::as_str)
        );
        let mut replaced = new_state(&catalog, "scope2");
        restore(&catalog, &mut replaced, &saved);
        assert_eq!("comic", replaced.category_id);
        assert_eq!(Some(""), replaced.extend.get("topic").map(String::as_str));
        let mut damaged = new_state(&catalog, "scope1");
        restore(
            &catalog,
            &mut damaged,
            "{\"scope\":\"scope1\",\"category\":\"ai\",\"extend\":{\"topic\":\"removed\",\"sort\":\"hot\"}}",
        );
        assert_eq!("ai", damaged.category_id);
        assert_eq!(Some(""), damaged.extend.get("topic").map(String::as_str));
        assert!(!serialize(&damaged).contains("sort"));
    }

    fn ai_topic_group() -> Group {
        group(
            "topic",
            "题材",
            "",
            vec![option("全部", ""), option("玄幻", "fantasy")],
        )
    }

    #[test]
    fn invalid_or_non_string_saved_choices_cannot_forge_filters() {
        let catalog = catalog(vec![category("comic", "AI漫剧", vec![topic_group()])]);
        for saved in [
            "not json",
            "[]",
            "{\"scope\":\"scope1\",\"category\":12}",
            "{\"scope\":\"scope1\",\"category\":\"comic\",\"extend\":{\"topic\":123}}",
        ] {
            let mut state = new_state(&catalog, "scope1");
            restore(&catalog, &mut state, saved);
            assert_eq!(Some(""), state.extend.get("topic").map(String::as_str));
            assert_eq!(1, state.extend.len());
        }
    }

    #[test]
    fn exact_whitespace_values_are_retained() {
        let catalog = catalog(vec![category(
            " comic ",
            "AI漫剧",
            vec![group(
                "topic",
                "题材",
                " native ",
                vec![option("默认", " native "), option("其他", "other")],
            )],
        )]);
        let state = new_state(&catalog, "scope");
        assert_eq!(" comic ", state.category_id);
        assert_eq!(
            Some(" native "),
            state.extend.get("topic").map(String::as_str)
        );
    }
}
