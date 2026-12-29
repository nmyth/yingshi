//! AiDj saved-state gates and pagination: exact source scope, declared native choices, query
//! equality and the three-unproductive-page stop. Catalog objects and cards stay on Android.

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

pub const CATEGORY: &str = "__category";
const MAX_PAGES: i32 = 500;
const MAX_UNPRODUCTIVE_PAGES: i32 = 3;

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Catalog {
    #[serde(default)]
    pub categories: Vec<Category>,
    #[serde(default)]
    pub complete: bool,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub groups: Vec<Group>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub initial: String,
    #[serde(default)]
    pub options: Vec<OptionItem>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OptionItem {
    #[serde(default)]
    pub value: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueryState {
    #[serde(default)]
    pub category_id: String,
    #[serde(default)]
    pub extend: IndexMap<String, String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageStep {
    pub next: i32,
    pub unproductive: i32,
    pub exhausted: bool,
}

#[derive(Clone, Debug)]
struct Restored {
    category_id: String,
    values: IndexMap<String, String>,
}

fn text(value: Option<&Value>) -> Option<String> {
    match value? {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(flag) => Some(flag.to_string()),
        _ => None,
    }
}

fn category<'a>(catalog: &'a Catalog, id: &str) -> Option<&'a Category> {
    catalog.categories.iter().find(|category| category.id == id)
}

fn default_value(group: &Group) -> String {
    if group
        .options
        .iter()
        .any(|option| option.value == group.initial)
    {
        group.initial.clone()
    } else {
        group
            .options
            .first()
            .map(|option| option.value.clone())
            .unwrap_or_default()
    }
}

fn defaults(category: &Category) -> IndexMap<String, String> {
    category
        .groups
        .iter()
        .map(|group| (group.key.clone(), default_value(group)))
        .collect()
}

fn default_state(catalog: &Catalog) -> Restored {
    let category_id = catalog
        .categories
        .first()
        .map(|category| category.id.clone())
        .unwrap_or_default();
    let values = category(catalog, &category_id)
        .map(defaults)
        .unwrap_or_default();
    Restored {
        category_id,
        values,
    }
}

fn select(catalog: &Catalog, state: &mut Restored, key: &str, value: &str) -> bool {
    let Some(category) = category(catalog, &state.category_id) else {
        return false;
    };
    let Some(group) = category.groups.iter().find(|group| group.key == key) else {
        return false;
    };
    if !group.options.iter().any(|option| option.value == value)
        || state.values.get(key).map(String::as_str) == Some(value)
    {
        return false;
    }
    state.values.insert(key.to_string(), value.to_string());
    true
}

fn restore(catalog: &Catalog, scope: &str, json: &serde_json::Map<String, Value>) -> Restored {
    let mut state = default_state(catalog);
    if text(json.get("scope")).as_deref() != Some(scope) {
        return state;
    }
    let Some(category_id) = text(json.get("category")) else {
        return state;
    };
    if category(catalog, &category_id).is_none() {
        return state;
    }
    state.category_id = category_id;
    state.values = category(catalog, &state.category_id)
        .map(defaults)
        .unwrap_or_default();
    let Some(Value::Object(extend)) = json.get("extend") else {
        return state;
    };
    for (key, value) in extend {
        if key == CATEGORY {
            continue;
        }
        if let Value::String(value) = value {
            select(catalog, &mut state, key, value);
        }
    }
    state
}

pub fn selection_restorable(catalog: &Catalog, scope: &str, saved: &str) -> bool {
    if catalog.complete || saved.is_empty() {
        return true;
    }
    let Ok(Value::Object(json)) = serde_json::from_str(saved) else {
        return true;
    };
    let Some(saved_scope) = json.get("scope").and_then(Value::as_str) else {
        return true;
    };
    if saved_scope != scope {
        return true;
    }
    let Some(category_id) = json.get("category").and_then(Value::as_str) else {
        return true;
    };
    if category_id.is_empty() {
        return true;
    }
    let restored = restore(catalog, scope, &json);
    if category_id != restored.category_id {
        return false;
    }
    let Some(Value::Object(extend)) = json.get("extend") else {
        return true;
    };
    for (key, value) in extend {
        if let Value::String(value) = value {
            if !value.is_empty() && restored.values.get(key) != Some(value) {
                return false;
            }
        }
    }
    true
}

pub fn same_query(first: &QueryState, second: &QueryState) -> bool {
    if first.category_id != second.category_id {
        return false;
    }
    let first: BTreeMap<&str, &str> = first
        .extend
        .iter()
        .filter(|(_, value)| !value.is_empty())
        .map(|(key, value)| (key.as_str(), value.as_str()))
        .collect();
    let second: BTreeMap<&str, &str> = second
        .extend
        .iter()
        .filter(|(_, value)| !value.is_empty())
        .map(|(key, value)| (key.as_str(), value.as_str()))
        .collect();
    first == second
}

pub fn default_state_eligible(saved: &str) -> bool {
    if saved.is_empty() {
        return true;
    }
    let Ok(Value::Object(json)) = serde_json::from_str(saved) else {
        return false;
    };
    let category = if json.contains_key("category") {
        let Some(value) = text(json.get("category")) else {
            return false;
        };
        value
    } else {
        String::new()
    };
    if !category.is_empty() && category != "comic" && category != "ai" {
        return false;
    }
    let Some(extend) = json.get("extend") else {
        return true;
    };
    let Value::Object(extend) = extend else {
        return true;
    };
    for value in extend.values() {
        if !value.is_number() && !value.is_boolean() && !value.is_string() {
            return false;
        }
        if text(Some(value)).as_deref() != Some("") {
            return false;
        }
    }
    true
}

pub fn native_state_eligible(saved: &str, scope: &str, catalog: &Catalog) -> bool {
    if saved.is_empty() {
        return true;
    }
    let Ok(Value::Object(json)) = serde_json::from_str(saved) else {
        return false;
    };
    if json.contains_key("scope") {
        let Some(saved_scope) = text(json.get("scope")) else {
            return false;
        };
        if saved_scope != scope {
            return true;
        }
    } else {
        return true;
    }
    let Some(category_id) = json.get("category").and_then(|value| text(Some(value))) else {
        return false;
    };
    let Some(category) = category(catalog, &category_id) else {
        return false;
    };
    let Some(extend) = json.get("extend") else {
        return true;
    };
    let Value::Object(extend) = extend else {
        return false;
    };
    for (key, value) in extend {
        let Value::String(value) = value else {
            return false;
        };
        if value.is_empty() {
            continue;
        }
        if !category.groups.iter().any(|group| {
            &group.key == key && group.options.iter().any(|option| &option.value == value)
        }) {
            return false;
        }
    }
    true
}

pub fn page_step(next: i32, unproductive: i32, page_count: i32, added: bool) -> PageStep {
    let unproductive = if added { 0 } else { unproductive + 1 };
    let exhausted = (page_count > 0 && next >= page_count)
        || next >= MAX_PAGES
        || unproductive >= MAX_UNPRODUCTIVE_PAGES;
    PageStep {
        next: next + 1,
        unproductive,
        exhausted,
    }
}

pub fn selection_restorable_json(
    catalog_json: &str,
    scope: &str,
    saved: &str,
) -> Result<bool, String> {
    let catalog: Catalog = serde_json::from_str(catalog_json).map_err(|error| error.to_string())?;
    Ok(selection_restorable(&catalog, scope, saved))
}

pub fn same_query_json(first_json: &str, second_json: &str) -> Result<bool, String> {
    let first: QueryState = serde_json::from_str(first_json).map_err(|error| error.to_string())?;
    let second: QueryState =
        serde_json::from_str(second_json).map_err(|error| error.to_string())?;
    Ok(same_query(&first, &second))
}

pub fn native_state_eligible_json(
    catalog_json: &str,
    scope: &str,
    saved: &str,
) -> Result<bool, String> {
    let catalog: Catalog = serde_json::from_str(catalog_json).map_err(|error| error.to_string())?;
    Ok(native_state_eligible(saved, scope, &catalog))
}

pub fn page_step_json(
    next: i32,
    unproductive: i32,
    page_count: i32,
    added: bool,
) -> Result<String, String> {
    serde_json::to_string(&page_step(next, unproductive, page_count, added))
        .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn option(value: &str) -> OptionItem {
        OptionItem {
            value: value.to_string(),
        }
    }

    fn group(key: &str, initial: &str, values: &[&str]) -> Group {
        Group {
            key: key.to_string(),
            initial: initial.to_string(),
            options: values.iter().map(|value| option(value)).collect(),
        }
    }

    fn category(id: &str, groups: Vec<Group>) -> Category {
        Category {
            id: id.to_string(),
            groups,
        }
    }

    fn catalog(complete: bool) -> Catalog {
        Catalog {
            categories: vec![
                category(
                    "comic",
                    vec![
                        group("topic", "", &["", "native:379"]),
                        group("sort", "", &["", "online_time"]),
                    ],
                ),
                category(
                    "ai",
                    vec![
                        group("topic", "", &["", "fantasy"]),
                        group("sort", "", &["", "online_time"]),
                    ],
                ),
            ],
            complete,
        }
    }

    fn partial_catalog() -> Catalog {
        Catalog {
            categories: vec![category(
                "comic",
                vec![
                    group("topic", "", &["", "other"]),
                    group("sort", "", &["", "online_time"]),
                ],
            )],
            complete: false,
        }
    }

    #[test]
    fn partial_metadata_rejects_removed_saved_topic() {
        let full = catalog(true);
        let saved =
            "{\"scope\":\"source\",\"category\":\"comic\",\"extend\":{\"topic\":\"native:379\"}}";
        assert!(selection_restorable(&full, "source", saved));
        assert!(!selection_restorable(&partial_catalog(), "source", saved));
        let removed =
            "{\"scope\":\"source\",\"category\":\"comic\",\"extend\":{\"topic\":\"gone\"}}";
        assert!(!selection_restorable(&partial_catalog(), "source", removed));
        assert!(selection_restorable(&partial_catalog(), "other", removed));
        assert!(selection_restorable(&partial_catalog(), "source", "broken"));
    }

    #[test]
    fn default_and_native_state_gates_require_declared_choices() {
        let empty =
            "{\"scope\":\"s\",\"category\":\"comic\",\"extend\":{\"topic\":\"\",\"sort\":\"\"}}";
        assert!(default_state_eligible(empty));
        assert!(default_state_eligible(""));
        assert!(!default_state_eligible(
            "{\"category\":\"movie\",\"extend\":{}}"
        ));
        assert!(!default_state_eligible(
            "{\"category\":\"comic\",\"extend\":{\"topic\":\"x\"}}"
        ));
        assert!(!default_state_eligible("not-json"));
        let native = "{\"scope\":\"s\",\"category\":\"ai\",\"extend\":{\"topic\":\"\",\"sort\":\"online_time\"}}";
        let full = catalog(true);
        assert!(native_state_eligible(native, "s", &full));
        assert!(!native_state_eligible(
            "{\"scope\":\"s\",\"category\":\"ai\",\"extend\":{\"topic\":\"native:379\"}}",
            "s",
            &full
        ));
        assert!(native_state_eligible(native, "other", &full));
        assert!(!native_state_eligible(
            "{\"scope\":\"s\",\"category\":\"made-up\"}",
            "s",
            &full
        ));
    }

    #[test]
    fn query_identity_ignores_empty_slots_but_not_category_or_real_values() {
        let first = QueryState {
            category_id: "comic".to_string(),
            extend: IndexMap::from([
                ("topic".to_string(), "".to_string()),
                ("sort".to_string(), "online_time".to_string()),
            ]),
        };
        let second = QueryState {
            category_id: "comic".to_string(),
            extend: IndexMap::from([("sort".to_string(), "online_time".to_string())]),
        };
        assert!(same_query(&first, &second));
        let reordered = QueryState {
            category_id: "comic".to_string(),
            extend: IndexMap::from([
                ("sort".to_string(), "online_time".to_string()),
                ("topic".to_string(), "".to_string()),
            ]),
        };
        assert!(same_query(&first, &reordered));
        let changed = QueryState {
            category_id: "ai".to_string(),
            extend: second.extend.clone(),
        };
        assert!(!same_query(&first, &changed));
    }

    #[test]
    fn pagination_stops_after_three_unproductive_pages() {
        let first = page_step(1, 0, 0, true);
        assert_eq!(
            PageStep {
                next: 2,
                unproductive: 0,
                exhausted: false
            },
            first
        );
        let empty = page_step(2, 0, 0, false);
        assert_eq!(1, empty.unproductive);
        assert!(!empty.exhausted);
        let repeated = page_step(3, 1, 0, false);
        assert_eq!(2, repeated.unproductive);
        assert!(!repeated.exhausted);
        let tail = page_step(4, 2, 0, false);
        assert_eq!(3, tail.unproductive);
        assert!(tail.exhausted);
    }

    #[test]
    fn pagination_honours_provider_count_and_the_hard_cap() {
        assert!(page_step(4, 0, 4, false).exhausted);
        assert!(!page_step(3, 0, 4, false).exhausted);
        assert!(page_step(500, 0, 0, true).exhausted);
        assert!(!page_step(499, 0, 0, true).exhausted);
    }
}
