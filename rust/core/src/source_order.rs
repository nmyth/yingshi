//! Card order for 电影筛选 / 电视筛选. Sources without their own 热度 sort go newest first, the
//! sources take turns, 首映时间 / 高分优先 sort the whole list, and versions of one title share the
//! first position. The plan is a list of `(slot, item)` indices; Java maps them back to `Vod`.

use regex::Regex;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Clone, Debug, Default, Deserialize)]
pub struct ItemField {
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub year: Option<String>,
    #[serde(default)]
    pub score: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct OrderInput {
    #[serde(default)]
    pub sort: String,
    #[serde(rename = "byYear", default)]
    pub by_year: Vec<bool>,
    #[serde(default)]
    pub slots: Vec<Vec<ItemField>>,
}

impl OrderInput {
    pub fn plan(&self) -> Vec<(usize, usize)> {
        order_plan(&self.slots, &self.by_year, &self.sort)
    }
}

fn language_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(
            r"\s*[(（\[【]\s*(?:粤|粵|粤语|粵語|粤配|粵配|国|國|国语|國語|普通话|普通話|国粤|國粵|国粤双语|國粵雙語|双语|雙語|国配|國配|原声|原聲|英语|英語)(?:版)?\s*[)）\]】]\s*$",
        )
        .unwrap()
    })
}

fn cantonese_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(r"[(（\[【]\s*(?:粤|粵|粤语|粵語|粤配|粵配)(?:版)?\s*[)）\]】]\s*$").unwrap()
    })
}

/// The title without trailing language marks such as (粤) or （国语）, case and spaces ignored.
pub fn base_title(title: &str) -> String {
    let mut value = title.trim().to_string();
    while let Some(found) = language_pattern().find(&value) {
        if found.start() >= value.len() {
            break;
        }
        value = value[..found.start()].trim().to_string();
    }
    value
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_lowercase()
}

pub fn cantonese(title: &str) -> bool {
    cantonese_pattern().find(title.trim()).is_some()
}

/// First standalone four-digit year starting with 18, 19 or 20; 0 when absent.
pub fn year(text: &str) -> i32 {
    let bytes = text.as_bytes();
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
                    return run.parse().unwrap_or(0);
                }
            }
        } else {
            index += 1;
        }
    }
    0
}

fn score(text: &str) -> f64 {
    let value = text.trim().parse::<f64>().unwrap_or(0.0);
    if value.is_nan() {
        f64::INFINITY
    } else {
        value
    }
}

fn title_of(item: &ItemField) -> &str {
    item.title.as_deref().unwrap_or("")
}

fn year_of(item: &ItemField) -> i32 {
    year(item.year.as_deref().unwrap_or(""))
}

/// Final `(slot, item)` order after per-source newest-first, round-robin merge, whole-list sort
/// and title dedup. `by_year[i]` says slot i could not sort by 热度 itself.
pub fn order_plan(slots: &[Vec<ItemField>], by_year: &[bool], sort: &str) -> Vec<(usize, usize)> {
    let heat = sort.is_empty() || sort == "U";
    let mut lists: Vec<Vec<usize>> = Vec::with_capacity(slots.len());
    for (index, slot) in slots.iter().enumerate() {
        let mut order: Vec<usize> = (0..slot.len()).collect();
        if heat && by_year.get(index).copied().unwrap_or(false) {
            order.sort_by(|left, right| year_of(&slot[*right]).cmp(&year_of(&slot[*left])));
        }
        lists.push(order);
    }

    let count = lists.iter().map(Vec::len).max().unwrap_or(0);
    let mut merged: Vec<(usize, usize)> = Vec::new();
    for position in 0..count {
        for (slot_index, list) in lists.iter().enumerate() {
            if position < list.len() {
                merged.push((slot_index, list[position]));
            }
        }
    }

    if sort == "S" {
        merged.sort_by(|left, right| {
            let left = score(slots[left.0][left.1].score.as_deref().unwrap_or(""));
            let right = score(slots[right.0][right.1].score.as_deref().unwrap_or(""));
            right.total_cmp(&left)
        });
    } else if sort == "R" {
        merged.sort_by(|left, right| {
            year_of(&slots[right.0][right.1]).cmp(&year_of(&slots[left.0][left.1]))
        });
    }

    dedupe_plan(slots, &merged)
}

fn dedupe_plan(slots: &[Vec<ItemField>], merged: &[(usize, usize)]) -> Vec<(usize, usize)> {
    let mut groups: Vec<Vec<(usize, usize)>> = Vec::new();
    let mut by_title: HashMap<String, Vec<(i32, usize)>> = HashMap::new();
    for &item in merged {
        let field = &slots[item.0][item.1];
        let base = base_title(title_of(field));
        let item_year = year_of(field);
        let mut found = None;
        if let Some(entries) = by_title.get(&base) {
            for (entry_year, group) in entries {
                if item_year == 0 || *entry_year == 0 || (entry_year - item_year).abs() <= 1 {
                    found = Some(*group);
                    break;
                }
            }
        }
        match found {
            Some(group) => groups[group].push(item),
            None => {
                let group = groups.len();
                groups.push(vec![item]);
                by_title.entry(base).or_default().push((item_year, group));
            }
        }
    }
    let mut result = Vec::with_capacity(groups.len());
    for members in groups {
        let mut chosen = members[0];
        if cantonese(title_of(&slots[chosen.0][chosen.1])) {
            for member in &members {
                if !cantonese(title_of(&slots[member.0][member.1])) {
                    chosen = *member;
                    break;
                }
            }
        }
        result.push(chosen);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(title: &str, year: &str) -> ItemField {
        ItemField {
            title: Some(title.to_string()),
            year: Some(year.to_string()),
            score: Some(String::new()),
        }
    }

    fn scored(title: &str, score: &str) -> ItemField {
        ItemField {
            title: Some(title.to_string()),
            year: Some(String::new()),
            score: Some(score.to_string()),
        }
    }

    fn titles(slots: &[Vec<ItemField>], plan: &[(usize, usize)]) -> Vec<String> {
        plan.iter()
            .map(|(slot, index)| title_of(&slots[*slot][*index]).to_string())
            .collect()
    }

    #[test]
    fn base_title_drops_only_language_marks() {
        let base = base_title("出更二人组");
        for title in [
            "出更二人组(粤)",
            "出更二人组(普通话)",
            "出更二人组（國語）",
            "出更二人组 [粤语版]",
            "出更二人组【国粤】",
            "出更二人组(粤)(国语)",
        ] {
            assert_eq!(base, base_title(title), "{title}");
        }
        assert_ne!(base, base_title("出更二人组(上)"));
        assert_ne!(base_title("英雄"), base_title("英雄(2024)"));
        assert_eq!("phantom", base_title(" Phan tom "));
    }

    #[test]
    fn versions_share_the_first_position_preferring_non_cantonese() {
        let slots = vec![vec![
            item("智勇双妹唛(粤)", "1990"),
            item("妙探对讲机(粤)", "1991"),
            item("智勇双妹唛(普通话)", "1990"),
            item("妙探对讲机", ""),
            item("另一部", "2020"),
        ]];
        let plan = order_plan(&slots, &[false], "U");
        assert_eq!(
            vec!["智勇双妹唛(普通话)", "妙探对讲机", "另一部"],
            titles(&slots, &plan)
        );
        let only_cantonese = vec![vec![item("A(粤)", "2000"), item("A(粵語)", "2000")]];
        assert_eq!(
            vec!["A(粤)"],
            titles(&only_cantonese, &order_plan(&only_cantonese, &[false], "U"))
        );
    }

    #[test]
    fn same_title_from_different_years_stays_separate() {
        let slots = vec![vec![
            item("小妇人", "1994"),
            item("小妇人", "2019"),
            item("小妇人", "2020"),
            item("小妇人(国语)", ""),
        ]];
        let plan = order_plan(&slots, &[false], "U");
        assert_eq!(vec!["小妇人", "小妇人"], titles(&slots, &plan));
        let years: Vec<String> = plan
            .iter()
            .map(|(slot, index)| slots[*slot][*index].year.clone().unwrap())
            .collect();
        assert_eq!(vec!["1994", "2019"], years);
    }

    #[test]
    fn heat_orders_unsorted_sources_newest_first_then_takes_turns() {
        let slots = vec![
            vec![
                item("老1", "1990"),
                item("新1", "2025"),
                item("无年份", ""),
                item("中1", "2010"),
            ],
            vec![item("热A", "2001"), item("热B", "2024")],
        ];
        let expected = vec!["新1", "热A", "中1", "热B", "老1", "无年份"];
        assert_eq!(
            expected,
            titles(&slots, &order_plan(&slots, &[true, false], "U"))
        );
        assert_eq!(
            expected,
            titles(&slots, &order_plan(&slots, &[true, false], ""))
        );
    }

    #[test]
    fn release_and_score_sort_the_whole_list() {
        let by_year = vec![
            vec![item("a1", "2000"), item("a2", "2023")],
            vec![item("b1", "2025"), item("b2", "")],
        ];
        assert_eq!(
            vec!["b1", "a2", "a1", "b2"],
            titles(&by_year, &order_plan(&by_year, &[true, true], "R"))
        );
        let by_score = vec![
            vec![scored("x", "7.1"), scored("y", "")],
            vec![scored("z", "9.0"), scored("w", "8.2")],
        ];
        assert_eq!(
            vec!["z", "w", "x", "y"],
            titles(&by_score, &order_plan(&by_score, &[true, true], "S"))
        );
    }

    #[test]
    fn duplicates_across_sources_are_merged_after_ordering() {
        let slots = vec![
            vec![item("同一部", "2024"), item("甲", "2023")],
            vec![item("同一部(国语)", "2024"), item("乙", "2022")],
        ];
        assert_eq!(
            vec!["同一部", "甲", "乙"],
            titles(&slots, &order_plan(&slots, &[false, false], "U"))
        );
    }

    #[test]
    fn years_are_standalone_four_digit_runs() {
        assert_eq!(2024, year("英雄(2024)"));
        assert_eq!(1994, year("小妇人 1994 4K"));
        assert_eq!(0, year("123456"));
        assert_eq!(0, year("20245"));
        assert_eq!(0, year(""));
        assert_eq!(0, year("第2季"));
    }
}
