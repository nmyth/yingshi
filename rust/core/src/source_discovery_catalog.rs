//! Source-discovery catalog mapping: the native result's types, filters and choices become the
//! planner's categories. Field whitespace is trimmed after the Java-side empty checks.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RawCatalog {
    #[serde(default)]
    pub types: Vec<RawType>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RawType {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub folder: bool,
    #[serde(default)]
    pub adult_declared: bool,
    #[serde(default)]
    pub filters: Vec<RawFilter>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RawFilter {
    #[serde(default)]
    pub key: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub init: Option<String>,
    #[serde(default)]
    pub choices: Vec<RawChoice>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RawChoice {
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub value: Option<String>,
    #[serde(default)]
    pub adult_declared: bool,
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
    pub name: String,
    pub adult_declared: bool,
    pub facets: Vec<Facet>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Facet {
    pub key: String,
    pub label: String,
    pub initial: String,
    pub choices: Vec<Choice>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Choice {
    pub label: String,
    pub value: String,
    pub adult_declared: bool,
}

fn text(value: Option<String>) -> String {
    value.unwrap_or_default()
}

pub fn map(raw: &RawCatalog) -> Catalog {
    let mut categories = Vec::new();
    for item in &raw.types {
        let id = text(item.id.clone());
        if id.is_empty() || item.folder {
            continue;
        }
        let mut facets = Vec::new();
        for filter in &item.filters {
            let key = text(filter.key.clone());
            if key.is_empty() {
                continue;
            }
            facets.push(Facet {
                key: key.trim().to_string(),
                label: text(filter.name.clone()).trim().to_string(),
                initial: text(filter.init.clone()).trim().to_string(),
                choices: filter
                    .choices
                    .iter()
                    .map(|choice| Choice {
                        label: text(choice.label.clone()).trim().to_string(),
                        value: text(choice.value.clone()).trim().to_string(),
                        adult_declared: choice.adult_declared,
                    })
                    .collect(),
            });
        }
        categories.push(Category {
            id: id.trim().to_string(),
            name: text(item.name.clone()).trim().to_string(),
            adult_declared: item.adult_declared,
            facets,
        });
    }
    Catalog { categories }
}

pub fn map_json(input: &str) -> Result<String, String> {
    let raw: RawCatalog = serde_json::from_str(input).map_err(|error| error.to_string())?;
    serde_json::to_string(&map(&raw)).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn choice(label: Option<&str>, value: Option<&str>, adult: bool) -> RawChoice {
        RawChoice {
            label: label.map(str::to_string),
            value: value.map(str::to_string),
            adult_declared: adult,
        }
    }

    fn filter(
        key: Option<&str>,
        name: Option<&str>,
        init: Option<&str>,
        choices: Vec<RawChoice>,
    ) -> RawFilter {
        RawFilter {
            key: key.map(str::to_string),
            name: name.map(str::to_string),
            init: init.map(str::to_string),
            choices,
        }
    }

    fn kind(
        id: Option<&str>,
        name: Option<&str>,
        folder: bool,
        adult: bool,
        filters: Vec<RawFilter>,
    ) -> RawType {
        RawType {
            id: id.map(str::to_string),
            name: name.map(str::to_string),
            folder,
            adult_declared: adult,
            filters,
        }
    }

    #[test]
    fn folders_and_empty_ids_are_not_categories() {
        let raw = RawCatalog {
            types: vec![
                kind(None, Some("无ID"), false, false, vec![]),
                kind(Some(""), Some("空ID"), false, false, vec![]),
                kind(Some("folder"), Some("文件夹"), true, false, vec![]),
                kind(Some("films"), Some(" 电影 "), false, false, vec![]),
            ],
        };
        let catalog = map(&raw);
        assert_eq!(1, catalog.categories.len());
        assert_eq!("films", catalog.categories[0].id);
        assert_eq!("电影", catalog.categories[0].name);
    }

    #[test]
    fn a_whitespace_key_passes_the_java_empty_check_and_is_trimmed_afterwards() {
        let raw = RawCatalog {
            types: vec![kind(
                Some("films"),
                Some("电影"),
                false,
                false,
                vec![
                    filter(None, Some("无键"), None, vec![]),
                    filter(Some(""), Some("空键"), None, vec![]),
                    filter(Some(" "), Some(" 类型 "), Some(" 全部 "), vec![]),
                    filter(Some("area"), Some("地区"), None, vec![]),
                ],
            )],
        };
        let catalog = map(&raw);
        let facets = &catalog.categories[0].facets;
        assert_eq!(2, facets.len());
        assert_eq!("", facets[0].key);
        assert_eq!("类型", facets[0].label);
        assert_eq!("全部", facets[0].initial);
        assert_eq!("area", facets[1].key);
    }

    #[test]
    fn choices_keep_order_trim_fields_and_preserve_adult_flags() {
        let raw = RawCatalog {
            types: vec![kind(
                Some(" films "),
                Some(" 电影 "),
                false,
                true,
                vec![filter(
                    Some("area"),
                    Some("地区"),
                    Some(""),
                    vec![
                        choice(Some(" 全部 "), Some(" "), false),
                        choice(Some(" 美国 "), Some(" US "), true),
                        choice(None, None, false),
                    ],
                )],
            )],
        };
        let catalog = map(&raw);
        let category = &catalog.categories[0];
        assert_eq!("films", category.id);
        assert!(category.adult_declared);
        let choices = &category.facets[0].choices;
        assert_eq!(3, choices.len());
        assert_eq!("全部", choices[0].label);
        assert_eq!("", choices[0].value);
        assert_eq!("美国", choices[1].label);
        assert_eq!("US", choices[1].value);
        assert!(choices[1].adult_declared);
        assert_eq!("", choices[2].label);
        assert_eq!("", choices[2].value);
    }

    #[test]
    fn the_json_entry_point_matches_the_struct_entry_point() {
        let raw: RawCatalog = serde_json::from_str(
            r#"{"types":[{"id":"films","name":"电影","folder":false,"adultDeclared":false,"filters":[{"key":"area","name":"地区","init":"","choices":[{"label":"美国","value":"US","adultDeclared":false}]}]}]}"#,
        )
        .unwrap();
        assert_eq!(
            serde_json::to_string(&map(&raw)).unwrap(),
            map_json(&serde_json::to_string(&raw).unwrap()).unwrap()
        );
    }
}
