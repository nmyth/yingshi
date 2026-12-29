//! Source-discovery query planning: canonical UI choices become only the categories and filter
//! values a source actually declares. The plan and item-admission rules live here; Gson objects,
//! `Vod` beans and the live source call stay on Android.

use crate::content_gate;
use crate::discovery_terms;
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Choice {
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub value: String,
    #[serde(default)]
    pub adult_declared: bool,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Facet {
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub initial: String,
    #[serde(default)]
    pub choices: Vec<Choice>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub facets: Vec<Facet>,
    #[serde(default)]
    pub adult_declared: bool,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    #[serde(default)]
    pub tab: i32,
    #[serde(default)]
    pub values: BTreeMap<String, String>,
}

impl State {
    pub fn value(&self, key: &str) -> &str {
        self.values.get(key).map(String::as_str).unwrap_or("")
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Query {
    #[serde(default)]
    pub category_id: String,
    #[serde(default)]
    pub category_name: String,
    #[serde(default)]
    pub extend: IndexMap<String, String>,
    #[serde(default)]
    pub adult: bool,
    #[serde(default)]
    pub mapped_constraints: Vec<String>,
    #[serde(default)]
    pub item_kind_required: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AcceptInput {
    pub state: State,
    pub query: Query,
    #[serde(default)]
    pub type_name: String,
    #[serde(default)]
    pub tags: String,
    #[serde(default)]
    pub year: String,
    #[serde(default)]
    pub area: String,
}

fn clean(value: &str) -> &str {
    value.trim()
}

fn add_mapped(mapped: &mut Vec<String>, key: &str) {
    if !mapped.iter().any(|item| item == key) {
        mapped.push(key.to_string());
    }
}

fn is_mapped(mapped: &[String], key: &str) -> bool {
    mapped.iter().any(|item| item == key)
}

fn known_kind(label: &str) -> bool {
    content_gate::is_movie(label)
        || content_gate::is_television(label)
        || content_gate::is_variety(label)
}

fn adult_values(label: &str, value: &str) -> bool {
    content_gate::is_adult(&[label.to_string(), value.to_string()])
}

fn adult_choice(facet: &Facet, choice: &Choice) -> bool {
    choice.adult_declared
        || adult_values(&choice.label, &choice.value)
        || content_gate::is_adult_age_choice(
            &facet.key,
            &facet.label,
            &[choice.label.clone(), choice.value.clone()],
        )
}

fn selected_adult(category: &Category, extend: &IndexMap<String, String>) -> bool {
    for facet in &category.facets {
        let Some(value) = extend.get(&facet.key) else {
            continue;
        };
        for choice in &facet.choices {
            if &choice.value == value && adult_choice(facet, choice) {
                return true;
            }
        }
    }
    false
}

fn kind_facet(facet: &Facet) -> bool {
    let label = discovery_terms::normalized(&facet.label);
    let key = discovery_terms::normalized(&facet.key);
    let named = matches!(
        label.as_str(),
        "type"
            | "form"
            | "category"
            | "kind"
            | "media"
            | "mediatype"
            | "类型"
            | "類型"
            | "形式"
            | "分类"
            | "分類"
            | "媒体"
            | "媒體"
            | "内容类型"
            | "內容類型"
    ) || matches!(
        key.as_str(),
        "type" | "form" | "category" | "kind" | "media" | "mediatype" | "class"
    );
    named
        && facet.choices.iter().any(|choice| {
            content_gate::is_television(&choice.label)
                || content_gate::is_variety(&choice.label)
                || matches!(
                    discovery_terms::normalized(&choice.label).as_str(),
                    "电影" | "電影" | "影片" | "movie" | "movies" | "film" | "films" | "cinema"
                )
        })
}

fn category_kind(state: &State, name: &str, adult: bool) -> bool {
    if state.tab == 4 {
        content_gate::is_movie(name)
            || (adult
                && content_gate::is_adult(&[name.to_string()])
                && !content_gate::is_television(name)
                && !content_gate::is_variety(name)
                && state.value("genre").is_empty())
    } else if state.value("type") == "综艺" {
        content_gate::is_variety(name)
    } else if state.value("type") == "电视剧" {
        content_gate::is_television(name)
    } else {
        content_gate::is_television(name) || content_gate::is_variety(name)
    }
}

fn kind_scopes(state: &State, category: &Category, adult: bool) -> Vec<Category> {
    if known_kind(&category.name) {
        return vec![category.clone()];
    }
    let Some((kind_index, kind)) = category
        .facets
        .iter()
        .enumerate()
        .find(|(_, facet)| kind_facet(facet))
    else {
        return vec![category.clone()];
    };
    let mut scopes = Vec::new();
    for choice in &kind.choices {
        if (!adult && adult_choice(kind, choice))
            || !known_kind(&choice.label)
            || !category_kind(state, &choice.label, false)
        {
            continue;
        }
        let facets = category
            .facets
            .iter()
            .enumerate()
            .map(|(index, facet)| {
                if index == kind_index {
                    Facet {
                        key: facet.key.clone(),
                        label: facet.label.clone(),
                        initial: choice.value.clone(),
                        choices: vec![choice.clone()],
                    }
                } else {
                    facet.clone()
                }
            })
            .collect();
        scopes.push(Category {
            id: category.id.clone(),
            name: format!("{} / {}", choice.label, category.name),
            facets,
            adult_declared: category.adult_declared,
        });
    }
    scopes
}

fn defaults(facets: &[Facet], adult: bool) -> Option<IndexMap<String, String>> {
    let mut values = IndexMap::new();
    for facet in facets {
        if facet.key.is_empty() || facet.choices.is_empty() {
            return None;
        }
        let choice = facet
            .choices
            .iter()
            .find(|choice| choice.value == facet.initial && (adult || !adult_choice(facet, choice)))
            .or_else(|| {
                facet
                    .choices
                    .iter()
                    .find(|choice| !adult_choice(facet, choice))
            })
            .or_else(|| if adult { facet.choices.first() } else { None })?;
        values.insert(facet.key.clone(), choice.value.clone());
    }
    Some(values)
}

fn facet<'a>(category: &'a Category, kind: &str) -> Option<&'a Facet> {
    for facet in &category.facets {
        let label = discovery_terms::normalized(&facet.label);
        let key = discovery_terms::normalized(&facet.key);
        let matches = match kind {
            "genre" | "form" => {
                matches!(
                    label.as_str(),
                    "genre" | "genres" | "style" | "form" | "category" | "type"
                ) || label.contains("类型")
                    || label.contains("類型")
                    || label.contains("题材")
                    || label.contains("題材")
                    || label.contains("形式")
                    || label.contains("风格")
                    || label.contains("風格")
                    || label.contains("分类")
                    || label.contains("分類")
                    || matches!(
                        key.as_str(),
                        "class" | "genre" | "genres" | "style" | "form" | "category"
                    )
            }
            "type" => {
                kind_facet(facet)
                    && facet.choices.iter().any(|choice| {
                        content_gate::is_television(&choice.label)
                            || content_gate::is_variety(&choice.label)
                    })
            }
            "region" => {
                matches!(label.as_str(), "area" | "region" | "country")
                    || label.contains("地区")
                    || label.contains("地區")
                    || label.contains("区域")
                    || label.contains("區域")
                    || label.contains("国家")
                    || label.contains("國家")
                    || matches!(key.as_str(), "area" | "region" | "country" | "countries")
            }
            "year" => {
                matches!(label.as_str(), "year" | "years" | "decade")
                    || label.contains('年')
                    || label.contains("年代")
                    || label.contains("时间")
                    || label.contains("時間")
                    || matches!(key.as_str(), "year" | "years" | "date")
            }
            "platform" => {
                matches!(label.as_str(), "platform" | "network" | "channel")
                    || label.contains("平台")
                    || label.contains("频道")
                    || label.contains("頻道")
                    || label.contains("电视台")
                    || label.contains("電視台")
                    || matches!(key.as_str(), "platform" | "network" | "channel")
            }
            "sort" => {
                matches!(label.as_str(), "sort" | "order" | "orderby")
                    || label.contains("排序")
                    || label.contains("顺序")
                    || label.contains("順序")
                    || matches!(key.as_str(), "sort" | "by" | "order" | "orderby")
            }
            _ => false,
        };
        if matches {
            if (kind == "genre" || kind == "form") && kind_facet(facet) {
                continue;
            }
            return Some(facet);
        }
    }
    None
}

fn match_choice<'a>(
    facet: &'a Facet,
    kind: &str,
    selected: &str,
    adult: bool,
) -> Option<&'a Choice> {
    facet.choices.iter().find(|choice| {
        if !adult && adult_choice(facet, choice) {
            return false;
        }
        match kind {
            "region" => discovery_terms::region_equivalent(selected, &choice.label),
            "year" => discovery_terms::year_equivalent(selected, &choice.label),
            "sort" => discovery_terms::sort_equivalent(selected, &choice.label, &choice.value),
            "type" => {
                if selected == "综艺" {
                    content_gate::is_variety(&choice.label)
                } else {
                    content_gate::is_television(&choice.label)
                }
            }
            _ => discovery_terms::text_equivalent(selected, &choice.label),
        }
    })
}

fn apply(
    key: &str,
    selected: &str,
    category: &Category,
    parameters: &mut Vec<IndexMap<String, String>>,
    mapped: &mut Vec<String>,
    adult: bool,
) -> bool {
    if selected.is_empty() {
        return true;
    }
    if let Some(facet) = facet(category, key) {
        if let Some(choice) = match_choice(facet, key, selected, adult) {
            for extend in parameters.iter_mut() {
                extend.insert(facet.key.clone(), choice.value.clone());
            }
            add_mapped(mapped, key);
            return true;
        }
        if key == "year" {
            if let Some((start, end)) = discovery_terms::year_range(selected) {
                if end - start <= 10 {
                    let years: Vec<&Choice> = facet
                        .choices
                        .iter()
                        .filter(|choice| adult || !adult_choice(facet, choice))
                        .filter(|choice| {
                            let year = discovery_terms::exact_year(&choice.label);
                            year >= start && year < end
                        })
                        .collect();
                    if !years.is_empty() && years.len() <= 10 {
                        let mut expanded = Vec::new();
                        for current in parameters.iter() {
                            for year in &years {
                                let mut extend = current.clone();
                                extend.insert(facet.key.clone(), year.value.clone());
                                expanded.push(extend);
                            }
                        }
                        *parameters = expanded;
                        add_mapped(mapped, key);
                        return true;
                    }
                }
            }
        }
        return false;
    }
    if key == "type" {
        add_mapped(mapped, key);
        return true;
    }
    if key == "genre" || key == "form" {
        if !discovery_terms::matches_text(selected, &[category.name.clone()]) {
            return false;
        }
        add_mapped(mapped, key);
        return true;
    }
    if key == "region" {
        let declared = discovery_terms::category_region(&category.name);
        if !declared.is_empty() {
            if !discovery_terms::region_matches(selected, &declared) {
                return false;
            }
            add_mapped(mapped, key);
        }
        return true;
    }
    key == "year"
}

pub fn plan(state: &State, categories: &[Category], adult_site: bool) -> Vec<Query> {
    if state.tab != 4 && state.tab != 5 {
        return Vec::new();
    }
    let adult = !state.value("content").is_empty();
    if !adult && adult_site {
        return Vec::new();
    }
    let mut result = Vec::new();
    for original in categories {
        if clean(&original.id).is_empty() {
            continue;
        }
        for category in kind_scopes(state, original, adult) {
            let adult_category =
                category.adult_declared || content_gate::is_adult(&[category.name.clone()]);
            let item_kind_required = adult && adult_category && !known_kind(&category.name);
            if !adult && adult_category {
                continue;
            }
            if !item_kind_required && !category_kind(state, &category.name, adult_category) {
                continue;
            }
            let Some(mut values) = defaults(&category.facets, adult) else {
                continue;
            };
            if adult && !adult_site && !adult_category && !selected_adult(&category, &values) {
                for facet in &category.facets {
                    if let Some(choice) = facet
                        .choices
                        .iter()
                        .find(|choice| adult_choice(facet, choice))
                    {
                        values.insert(facet.key.clone(), choice.value.clone());
                        break;
                    }
                }
            }
            let declared_adult = adult_site || adult_category || selected_adult(&category, &values);
            let mut parameters = vec![values];
            let mut mapped = Vec::new();
            let form = if state.tab == 4 {
                state.value("genre")
            } else if state.value("type") == "综艺" {
                state.value("show_form")
            } else {
                state.value("tv_form")
            };
            let form_key = if state.tab == 4 { "genre" } else { "form" };
            if !apply(
                form_key,
                form,
                &category,
                &mut parameters,
                &mut mapped,
                adult,
            ) {
                continue;
            }
            if state.tab == 5
                && !apply(
                    "type",
                    state.value("type"),
                    &category,
                    &mut parameters,
                    &mut mapped,
                    adult,
                )
            {
                continue;
            }
            if item_kind_required {
                mapped.retain(|key| key != "type");
            }
            let mut applicable = true;
            for (key, value) in [
                ("region", state.value("region")),
                ("year", state.value("year")),
                ("platform", state.value("platform")),
            ] {
                if !apply(key, value, &category, &mut parameters, &mut mapped, adult) {
                    applicable = false;
                    break;
                }
            }
            if !applicable {
                continue;
            }
            if let Some(sort) = facet(&category, "sort") {
                if let Some(choice) = match_choice(sort, "sort", state.value("sort"), adult) {
                    for extend in parameters.iter_mut() {
                        extend.insert(sort.key.clone(), choice.value.clone());
                    }
                    add_mapped(&mut mapped, "sort");
                }
            }
            for extend in parameters {
                let scoped = adult_site || adult_category || selected_adult(&category, &extend);
                if (!adult && scoped) || (adult && declared_adult && !scoped) {
                    continue;
                }
                result.push(Query {
                    category_id: clean(&category.id).to_string(),
                    category_name: clean(&category.name).to_string(),
                    extend,
                    adult: scoped,
                    mapped_constraints: mapped.clone(),
                    item_kind_required,
                });
            }
        }
    }
    if adult {
        result.sort_by(|left, right| right.adult.cmp(&left.adult));
    }
    result
}

pub fn accepts(input: &AcceptInput) -> bool {
    let state = &input.state;
    let query = &input.query;
    if state.tab != 4 && state.tab != 5 {
        return false;
    }
    let adult = !state.value("content").is_empty();
    let adult_item = content_gate::is_adult(&[input.type_name.clone(), input.tags.clone()]);
    if !adult && (query.adult || adult_item) {
        return false;
    }
    if adult && !query.adult && !adult_item {
        return false;
    }
    let explicit_kind = known_kind(&input.type_name);
    if query.item_kind_required && !explicit_kind {
        return false;
    }
    let kind = if explicit_kind {
        input.type_name.as_str()
    } else {
        query.category_name.as_str()
    };
    if explicit_kind
        && known_kind(&query.category_name)
        && (content_gate::is_movie(&input.type_name)
            != content_gate::is_movie(&query.category_name)
            || content_gate::is_television(&input.type_name)
                != content_gate::is_television(&query.category_name)
            || content_gate::is_variety(&input.type_name)
                != content_gate::is_variety(&query.category_name))
    {
        return false;
    }
    if !category_kind(state, kind, adult && (query.adult || adult_item)) {
        return false;
    }
    if state.tab == 5
        && !state.value("type").is_empty()
        && !is_mapped(&query.mapped_constraints, "type")
    {
        if state.value("type") == "综艺" {
            if !content_gate::is_variety(kind) {
                return false;
            }
        } else if !content_gate::is_television(kind) {
            return false;
        }
    }
    let form = if state.tab == 4 {
        state.value("genre")
    } else if state.value("type") == "综艺" {
        state.value("show_form")
    } else {
        state.value("tv_form")
    };
    let form_key = if state.tab == 4 { "genre" } else { "form" };
    let item_labels = [input.type_name.clone(), input.tags.clone()];
    if !form.is_empty()
        && discovery_terms::has_genre(&item_labels)
        && !discovery_terms::matches_text(form, &item_labels)
    {
        return false;
    }
    if !form.is_empty()
        && !is_mapped(&query.mapped_constraints, form_key)
        && !discovery_terms::matches_text(
            form,
            &[
                input.type_name.clone(),
                input.tags.clone(),
                query.category_name.clone(),
            ],
        )
    {
        return false;
    }
    let region = state.value("region");
    if !region.is_empty()
        && !clean(&input.area).is_empty()
        && !discovery_terms::region_matches(region, &input.area)
    {
        return false;
    }
    let category_area = discovery_terms::category_region(&query.category_name);
    if !category_area.is_empty()
        && !clean(&input.area).is_empty()
        && !discovery_terms::region_matches(&category_area, &input.area)
    {
        return false;
    }
    if !region.is_empty()
        && !is_mapped(&query.mapped_constraints, "region")
        && !discovery_terms::region_matches(region, &input.area)
    {
        return false;
    }
    let selected_year = state.value("year");
    if !selected_year.is_empty()
        && !clean(&input.year).is_empty()
        && !discovery_terms::year_matches(selected_year, &input.year)
    {
        return false;
    }
    if !selected_year.is_empty()
        && !is_mapped(&query.mapped_constraints, "year")
        && !discovery_terms::year_matches(selected_year, &input.year)
    {
        return false;
    }
    state.value("platform").is_empty() || is_mapped(&query.mapped_constraints, "platform")
}

pub fn plan_json(
    state_json: &str,
    categories_json: &str,
    adult_site: bool,
) -> Result<String, String> {
    let state: State = serde_json::from_str(state_json).map_err(|error| error.to_string())?;
    let categories: Vec<Category> =
        serde_json::from_str(categories_json).map_err(|error| error.to_string())?;
    serde_json::to_string(&plan(&state, &categories, adult_site)).map_err(|error| error.to_string())
}

pub fn accepts_json(input_json: &str) -> Result<bool, String> {
    let input: AcceptInput = serde_json::from_str(input_json).map_err(|error| error.to_string())?;
    Ok(accepts(&input))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn choice(label: &str, value: &str) -> Choice {
        Choice {
            label: label.to_string(),
            value: value.to_string(),
            adult_declared: false,
        }
    }

    fn flagged(label: &str, value: &str) -> Choice {
        Choice {
            label: label.to_string(),
            value: value.to_string(),
            adult_declared: true,
        }
    }

    fn facet(key: &str, label: &str, initial: &str, choices: Vec<Choice>) -> Facet {
        Facet {
            key: key.to_string(),
            label: label.to_string(),
            initial: initial.to_string(),
            choices,
        }
    }

    fn category(id: &str, name: &str, facets: Vec<Facet>) -> Category {
        Category {
            id: id.to_string(),
            name: name.to_string(),
            facets,
            adult_declared: false,
        }
    }

    fn state(tab: i32, values: &[(&str, &str)]) -> State {
        State {
            tab,
            values: values
                .iter()
                .map(|(key, value)| (key.to_string(), value.to_string()))
                .collect(),
        }
    }

    fn accept(state: State, query: Query, kind: &str, tags: &str, year: &str, area: &str) -> bool {
        accepts(&AcceptInput {
            state,
            query,
            type_name: kind.to_string(),
            tags: tags.to_string(),
            year: year.to_string(),
            area: area.to_string(),
        })
    }

    #[test]
    fn opaque_ids_facet_keys_and_declared_defaults_are_preserved() {
        let film = category(
            "film::opaque",
            "电影",
            vec![
                facet(
                    "flavor",
                    "类型",
                    "v-any",
                    vec![choice("全部", "v-any"), choice("喜剧", "v-44")],
                ),
                facet(
                    "loc",
                    "地区",
                    "a-any",
                    vec![choice("全部", "a-any"), choice("内地", "a-cn")],
                ),
                facet(
                    "released",
                    "年代",
                    "y-all",
                    vec![choice("全部", "y-all"), choice("2025", "y-5")],
                ),
                facet(
                    "other",
                    "线路",
                    "opaque-default",
                    vec![choice("默认", "opaque-default")],
                ),
                facet(
                    "sequence",
                    "排序",
                    "s-base",
                    vec![choice("近期热度", "s-base"), choice("评分", "s-score")],
                ),
            ],
        );
        let selected = state(
            4,
            &[
                ("genre", "喜剧"),
                ("region", "中国大陆"),
                ("year", "2025"),
                ("sort", "S"),
            ],
        );
        let planned = plan(
            &selected,
            &[film, category("drama", "国产剧", vec![])],
            false,
        );
        assert_eq!(1, planned.len());
        let query = &planned[0];
        assert_eq!("film::opaque", query.category_id);
        assert_eq!("v-44", query.extend["flavor"]);
        assert_eq!("a-cn", query.extend["loc"]);
        assert_eq!("y-5", query.extend["released"]);
        assert_eq!("opaque-default", query.extend["other"]);
        assert_eq!("s-score", query.extend["sequence"]);
        assert_eq!(
            vec!["genre", "region", "year", "sort"],
            query.mapped_constraints
        );
        assert!(accept(selected.clone(), query.clone(), "", "", "", ""));
        assert!(!accept(selected, query.clone(), "国产剧", "", "", ""));
    }

    #[test]
    fn normal_mode_never_uses_adult_categories_sites_or_initial_choices() {
        let content = facet(
            "age",
            "内容",
            "x18",
            vec![choice("18+", "x18"), choice("普通", "safe")],
        );
        let categories = vec![
            category("movie", "电影", vec![content]),
            category("adult", "成人", vec![]),
            category("education", "成人教育", vec![]),
        ];
        let normal = plan(&state(4, &[]), &categories, false);
        assert_eq!(1, normal.len());
        assert_eq!("safe", normal[0].extend["age"]);
        assert!(!normal[0].adult);
        assert!(plan(&state(4, &[]), &categories, true).is_empty());
        assert!(plan(
            &state(4, &[]),
            &[category(
                "only",
                "电影",
                vec![facet("age", "内容", "XXX", vec![choice("XXX", "XXX")])]
            )],
            false
        )
        .is_empty());
    }

    #[test]
    fn adult_mode_prioritizes_declared_scope_and_needs_item_proof_for_fallback() {
        let movie = state(4, &[("content", "情色")]);
        let categories = vec![
            category("regular", "电影", vec![]),
            category("adult", "成人", vec![]),
            category(
                "faceted",
                "电影",
                vec![facet(
                    "content",
                    "内容",
                    "safe",
                    vec![choice("普通", "safe"), choice("伦理", "E")],
                )],
            ),
            category("education", "成人教育", vec![]),
            category("drama", "电视剧", vec![]),
        ];
        let queries = plan(&movie, &categories, false);
        assert_eq!(
            vec!["adult", "faceted", "regular"],
            queries
                .iter()
                .map(|query| query.category_id.as_str())
                .collect::<Vec<_>>()
        );
        assert_eq!("E", queries[1].extend["content"]);
        assert!(queries[0].adult);
        assert!(queries[1].adult);
        assert!(!queries[2].adult);
        assert!(!accept(
            movie.clone(),
            queries[2].clone(),
            "电影",
            "",
            "",
            ""
        ));
        assert!(accept(
            movie.clone(),
            queries[2].clone(),
            "电影",
            "18+",
            "",
            ""
        ));
        let tv = state(5, &[("content", "情色")]);
        let generic = plan(&tv, &[category("adult", "成人", vec![])], false);
        assert!(generic[0].item_kind_required);
        assert!(!accept(tv.clone(), generic[0].clone(), "", "", "", ""));
        assert!(!accept(tv.clone(), generic[0].clone(), "电影", "", "", ""));
        assert!(accept(tv, generic[0].clone(), "电视剧", "", "", ""));
    }

    #[test]
    fn unsupported_conditions_are_excluded_instead_of_ignored() {
        let categories = vec![category("movie", "电影", vec![])];
        assert!(plan(&state(4, &[("genre", "喜剧")]), &categories, false).is_empty());
        assert!(plan(
            &state(5, &[("platform", "Netflix")]),
            &[category("tv", "电视剧", vec![])],
            false
        )
        .is_empty());
        let regional = category(
            "movie",
            "电影",
            vec![facet(
                "loc",
                "地区",
                "all",
                vec![choice("全部", "all"), choice("美国", "US")],
            )],
        );
        assert!(plan(&state(4, &[("region", "韩国")]), &[regional], false).is_empty());
        let year = category(
            "movie",
            "电影",
            vec![facet(
                "y",
                "年代",
                "all",
                vec![choice("全部", "all"), choice("2024", "four")],
            )],
        );
        assert!(plan(&state(4, &[("year", "2025")]), &[year], false).is_empty());
    }

    #[test]
    fn missing_facets_require_item_metadata_and_accept_aliases() {
        let selected = state(4, &[("region", "华语"), ("year", "90年代")]);
        let query = plan(&selected, &[category("films", "电影", vec![])], false).remove(0);
        assert!(query.extend.is_empty());
        assert!(!accept(selected.clone(), query.clone(), "电影", "", "", ""));
        assert!(accept(
            selected.clone(),
            query.clone(),
            "电影",
            "",
            "1995",
            "中国香港"
        ));
        assert!(!accept(
            selected,
            query.clone(),
            "电影",
            "",
            "2001",
            "中国香港"
        ));
        let korea = state(5, &[("region", "韩国")]);
        let kdrama = plan(
            &korea,
            &[
                category("K", "韩剧", vec![]),
                category("C", "国产剧", vec![]),
            ],
            false,
        )
        .remove(0);
        assert_eq!("K", kdrama.category_id);
        assert!(accept(korea, kdrama, "", "", "", ""));
    }

    #[test]
    fn decade_expands_only_declared_years_and_caps_at_ten() {
        let movie = category(
            "movie",
            "电影",
            vec![facet(
                "opaque-year",
                "年代",
                "all",
                vec![
                    choice("全部", "all"),
                    choice("1990", "a"),
                    choice("1994", "b"),
                    choice("2000", "c"),
                ],
            )],
        );
        let selected = state(4, &[("year", "90年代")]);
        let queries = plan(&selected, &[movie], false);
        assert_eq!(
            vec!["a", "b"],
            queries
                .iter()
                .map(|query| query.extend["opaque-year"].as_str())
                .collect::<Vec<_>>()
        );
        assert!(queries.iter().all(|query| accept(
            selected.clone(),
            query.clone(),
            "",
            "",
            "",
            ""
        )));
    }

    #[test]
    fn broad_catalogs_use_declared_kind_choices_and_keep_other_defaults() {
        let all = category(
            "catalog::opaque",
            "全部",
            vec![
                facet(
                    "media",
                    "形式",
                    "any",
                    vec![
                        choice("全部", "any"),
                        choice("电影", "m!"),
                        choice("电视剧", "t!"),
                        choice("综艺", "s!"),
                    ],
                ),
                facet(
                    "route",
                    "线路",
                    "line-2",
                    vec![choice("一", "line-1"), choice("二", "line-2")],
                ),
            ],
        );
        let movie = state(4, &[]);
        let film = plan(&movie, &[all.clone()], false).remove(0);
        assert_eq!("catalog::opaque", film.category_id);
        assert_eq!("m!", film.extend["media"]);
        assert_eq!("line-2", film.extend["route"]);
        assert!(accept(movie, film.clone(), "", "", "", ""));
        assert!(!accept(state(4, &[]), film, "电视剧", "", "", ""));
        let drama = state(5, &[("type", "电视剧")]);
        let tv = plan(&drama, &[all.clone()], false).remove(0);
        assert_eq!("t!", tv.extend["media"]);
        assert!(tv.mapped_constraints.contains(&"type".to_string()));
        assert!(accept(drama, tv.clone(), "", "", "", ""));
        assert!(!accept(
            state(5, &[("type", "电视剧")]),
            tv,
            "综艺",
            "",
            "",
            ""
        ));
        assert_eq!(
            vec!["t!", "s!"],
            plan(&state(5, &[]), &[all], false)
                .iter()
                .map(|query| query.extend["media"].as_str())
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn aliases_map_labels_without_inventing_values() {
        let movie = category(
            "film",
            "Movie",
            vec![
                facet(
                    "opaque-g",
                    "Genre",
                    "A",
                    vec![choice("All", "A"), choice("Comedy", "C")],
                ),
                facet(
                    "opaque-a",
                    "Region",
                    "A",
                    vec![choice("All", "A"), choice("South Korea", "K")],
                ),
            ],
        );
        let selected = state(4, &[("genre", "喜剧"), ("region", "韩国")]);
        let query = plan(&selected, &[movie], false).remove(0);
        assert_eq!("C", query.extend["opaque-g"]);
        assert_eq!("K", query.extend["opaque-a"]);
        assert!(accept(selected, query, "Movie", "", "", ""));
    }

    #[test]
    fn remote_mapping_never_overrides_contradictory_item_metadata() {
        let movie = category(
            "films",
            "电影",
            vec![
                facet(
                    "g",
                    "类型",
                    "all",
                    vec![choice("全部", "all"), choice("喜剧", "g1")],
                ),
                facet(
                    "y",
                    "年代",
                    "all",
                    vec![choice("全部", "all"), choice("2025", "y5")],
                ),
                facet(
                    "r",
                    "地区",
                    "all",
                    vec![choice("全部", "all"), choice("中国大陆", "rC")],
                ),
            ],
        );
        let filtered = state(
            4,
            &[("genre", "喜剧"), ("year", "2025"), ("region", "中国大陆")],
        );
        let query = plan(&filtered, &[movie], false).remove(0);
        assert!(accept(filtered.clone(), query.clone(), "电影", "", "", ""));
        assert!(accept(
            filtered.clone(),
            query.clone(),
            "喜剧片",
            "爱情,喜剧",
            "2025",
            "内地"
        ));
        assert!(!accept(
            filtered.clone(),
            query.clone(),
            "爱情片",
            "",
            "2025",
            "内地"
        ));
        assert!(!accept(
            filtered.clone(),
            query.clone(),
            "电影",
            "动作",
            "2025",
            "内地"
        ));
        assert!(!accept(
            filtered.clone(),
            query.clone(),
            "电影",
            "喜剧",
            "2024",
            "内地"
        ));
        assert!(!accept(
            filtered.clone(),
            query.clone(),
            "电影",
            "喜剧",
            "2025",
            "美国"
        ));
        assert!(!accept(filtered, query, "电视剧", "喜剧", "2025", "内地"));
    }

    #[test]
    fn generic_adult_catalog_requires_item_kind_and_never_pollutes_other_media() {
        let generic = category("restricted-mixed", "成人", vec![]);
        let movie = state(4, &[("content", "情色")]);
        let tv = state(5, &[("content", "情色")]);
        let film = plan(&movie, &[generic.clone()], false).remove(0);
        let drama = plan(&tv, &[generic], false).remove(0);
        assert!(film.item_kind_required);
        assert!(drama.item_kind_required);
        assert!(accept(movie.clone(), film.clone(), "电影", "", "", ""));
        assert!(!accept(movie, film, "电视剧", "", "", ""));
        assert!(accept(tv.clone(), drama.clone(), "电视剧", "", "", ""));
        assert!(accept(tv.clone(), drama.clone(), "综艺", "", "", ""));
        assert!(!accept(tv, drama, "其他", "", "", ""));
    }

    #[test]
    fn raw_adult_declarations_survive_kind_scoping_and_stay_out_of_normal_mode() {
        let movie = Category {
            id: "opaque-movie".to_string(),
            name: "电影".to_string(),
            facets: vec![],
            adult_declared: true,
        };
        let tv = Category {
            id: "opaque-tv".to_string(),
            name: "电视剧".to_string(),
            facets: vec![],
            adult_declared: true,
        };
        let broad = Category {
            id: "opaque-broad".to_string(),
            name: "全部".to_string(),
            facets: vec![facet(
                "kind",
                "形式",
                "any",
                vec![
                    choice("全部", "any"),
                    choice("电影", "m"),
                    choice("电视剧", "t"),
                ],
            )],
            adult_declared: true,
        };
        for tab in [4, 5] {
            assert!(plan(
                &state(tab, &[]),
                &[movie.clone(), tv.clone(), broad.clone()],
                false
            )
            .is_empty());
            let restricted = state(tab, &[("content", "情色")]);
            let queries = plan(
                &restricted,
                &[movie.clone(), tv.clone(), broad.clone()],
                false,
            );
            assert_eq!(2, queries.len());
            assert!(queries.iter().all(|query| query.adult));
            assert!(queries.iter().all(|query| !query.item_kind_required));
            assert!(accept(restricted, queries[1].clone(), "", "", "", ""));
        }
        let flagged = flagged("限制选项", "opaque-restricted");
        let source = category(
            "opaque-movie",
            "电影",
            vec![facet(
                "source-gate",
                "内容",
                "opaque-restricted",
                vec![flagged, choice("普通", "opaque-ordinary")],
            )],
        );
        let adult = plan(&state(4, &[("content", "情色")]), &[source.clone()], false).remove(0);
        assert!(adult.adult);
        assert_eq!("opaque-restricted", adult.extend["source-gate"]);
        let normal = plan(&state(4, &[]), &[source], false).remove(0);
        assert!(!normal.adult);
        assert_eq!("opaque-ordinary", normal.extend["source-gate"]);
    }
}
