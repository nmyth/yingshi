//! AiDj catalog normalization: label trimming, first-wins option/group/category dedup and the
//! declaration filters that keep the native source's ids and values unchanged.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub const CATEGORY: &str = "__category";

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawCatalog {
    #[serde(default)]
    pub categories: Vec<RawCategory>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawCategory {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub groups: Vec<RawGroup>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawGroup {
    #[serde(default)]
    pub key: Option<String>,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub initial: Option<String>,
    #[serde(default)]
    pub options: Vec<RawOption>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawOption {
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub value: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Catalog {
    pub categories: Vec<Category>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    pub id: String,
    pub label: String,
    pub groups: Vec<Group>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    pub key: String,
    pub label: String,
    pub initial: String,
    pub options: Vec<OptionItem>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OptionItem {
    pub label: String,
    pub value: String,
}

fn text(value: Option<String>) -> String {
    value.unwrap_or_default()
}

fn options(raw: &[RawOption]) -> Vec<OptionItem> {
    let mut seen = HashSet::new();
    let mut result = Vec::new();
    for option in raw {
        let label = text(option.label.clone()).trim().to_string();
        let value = text(option.value.clone());
        if label.is_empty() || !seen.insert(value.clone()) {
            continue;
        }
        result.push(OptionItem { label, value });
    }
    result
}

fn group(raw: &RawGroup) -> Option<Group> {
    let key = text(raw.key.clone());
    let options = options(&raw.options);
    if key.is_empty() || key == CATEGORY || options.is_empty() {
        return None;
    }
    Some(Group {
        key,
        label: text(raw.label.clone()).trim().to_string(),
        initial: text(raw.initial.clone()),
        options,
    })
}

fn category(raw: &RawCategory) -> Option<Category> {
    let id = text(raw.id.clone());
    let label = text(raw.label.clone()).trim().to_string();
    if id.is_empty() || label.is_empty() {
        return None;
    }
    let mut seen = HashSet::new();
    let mut groups = Vec::new();
    for raw in &raw.groups {
        let Some(group) = group(raw) else {
            continue;
        };
        if seen.insert(group.key.clone()) {
            groups.push(group);
        }
    }
    Some(Category { id, label, groups })
}

pub fn normalize(raw: &RawCatalog) -> Catalog {
    let mut seen = HashSet::new();
    let mut categories = Vec::new();
    for raw in &raw.categories {
        let Some(category) = category(raw) else {
            continue;
        };
        if seen.insert(category.id.clone()) {
            categories.push(category);
        }
    }
    Catalog { categories }
}

pub fn normalize_json(input: &str) -> Result<String, String> {
    let raw: RawCatalog = serde_json::from_str(input).map_err(|error| error.to_string())?;
    serde_json::to_string(&normalize(&raw)).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn option(label: Option<&str>, value: Option<&str>) -> RawOption {
        RawOption {
            label: label.map(str::to_string),
            value: value.map(str::to_string),
        }
    }

    fn group(key: Option<&str>, label: Option<&str>, options: Vec<RawOption>) -> RawGroup {
        RawGroup {
            key: key.map(str::to_string),
            label: label.map(str::to_string),
            initial: None,
            options,
        }
    }

    fn category(id: Option<&str>, label: Option<&str>, groups: Vec<RawGroup>) -> RawCategory {
        RawCategory {
            id: id.map(str::to_string),
            label: label.map(str::to_string),
            groups,
        }
    }

    #[test]
    fn option_labels_are_trimmed_and_the_first_legal_value_wins() {
        let raw = RawCatalog {
            categories: vec![category(
                Some("comic"),
                Some(" AI漫剧 "),
                vec![group(
                    Some("topic"),
                    Some(" 题材 "),
                    vec![
                        option(Some("   "), Some("empty")),
                        option(Some(" 全部 "), Some("")),
                        option(Some("重复"), Some("")),
                        option(Some("爱情"), Some("romance")),
                        option(Some("爱情二"), Some("romance")),
                    ],
                )],
            )],
        };
        let catalog = normalize(&raw);
        assert_eq!("AI漫剧", catalog.categories[0].label);
        let group = &catalog.categories[0].groups[0];
        assert_eq!("题材", group.label);
        assert_eq!(
            vec!["", "romance"],
            group
                .options
                .iter()
                .map(|option| option.value.as_str())
                .collect::<Vec<_>>()
        );
        assert_eq!(
            vec!["全部", "爱情"],
            group
                .options
                .iter()
                .map(|option| option.label.as_str())
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn unsupported_groups_and_empty_options_do_not_create_phantom_facets() {
        let raw = RawCatalog {
            categories: vec![category(
                Some("comic"),
                Some("AI漫剧"),
                vec![
                    group(Some("empty"), Some("无选项"), vec![]),
                    group(
                        Some(CATEGORY),
                        Some("类型"),
                        vec![option(Some("x"), Some("x"))],
                    ),
                    group(Some(""), Some("无键"), vec![option(Some("x"), Some("x"))]),
                    group(
                        Some("topic"),
                        Some("题材"),
                        vec![option(Some("全部"), Some(""))],
                    ),
                    group(
                        Some("topic"),
                        Some("重复"),
                        vec![option(Some("爱情"), Some("romance"))],
                    ),
                ],
            )],
        };
        let catalog = normalize(&raw);
        let groups = &catalog.categories[0].groups;
        assert_eq!(1, groups.len());
        assert_eq!("topic", groups[0].key);
        assert_eq!("题材", groups[0].label);
        assert_eq!(1, groups[0].options.len());
    }

    #[test]
    fn categories_require_an_id_and_label_and_keep_the_first_occurrence() {
        let raw = RawCatalog {
            categories: vec![
                category(
                    Some(""),
                    Some("无ID"),
                    vec![group(
                        Some("topic"),
                        Some("题材"),
                        vec![option(Some("全部"), Some(""))],
                    )],
                ),
                category(
                    Some("comic"),
                    Some("  "),
                    vec![group(
                        Some("topic"),
                        Some("题材"),
                        vec![option(Some("全部"), Some(""))],
                    )],
                ),
                category(
                    Some("comic"),
                    Some(" AI漫剧 "),
                    vec![group(
                        Some("topic"),
                        Some("题材"),
                        vec![option(Some("全部"), Some(""))],
                    )],
                ),
                category(
                    Some("comic"),
                    Some("重复类别"),
                    vec![group(
                        Some("topic"),
                        Some("题材"),
                        vec![option(Some("全部"), Some(""))],
                    )],
                ),
            ],
        };
        let catalog = normalize(&raw);
        assert_eq!(1, catalog.categories.len());
        assert_eq!("comic", catalog.categories[0].id);
        assert_eq!("AI漫剧", catalog.categories[0].label);
    }

    #[test]
    fn keys_initial_values_and_values_keep_their_exact_whitespace() {
        let raw: RawCatalog = serde_json::from_str(
            r#"{"categories":[{"id":" comic ","label":"AI漫剧","groups":[{"key":" topic ","label":"题材","initial":" native ","options":[{"label":"默认","value":" native "}]}]}]}"#,
        )
        .unwrap();
        let catalog = normalize(&raw);
        let category = &catalog.categories[0];
        assert_eq!(" comic ", category.id);
        let group = &category.groups[0];
        assert_eq!(" topic ", group.key);
        assert_eq!(" native ", group.initial);
        assert_eq!(" native ", group.options[0].value);
    }
}
