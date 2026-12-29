//! Aggregate search ordering: an exact title, then one containing the query, then the rest;
//! a recently failing card ranks after a healthy one with the same title; equal cards keep the
//! order their sources finished in. The same card listed twice by one source appears once.

use std::collections::HashSet;

use serde::Serialize;

use crate::ranker;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Ranked {
    pub index: usize,
    pub score: i32,
}

/// Orders the cards by score, then by health penalty (0 is healthy), then by arrival, and drops
/// exact duplicate cards. The first occurrence of a duplicate wins.
pub fn order(
    ids: &[String],
    titles: &[String],
    keyword: &str,
    penalties: &[i32],
    limit: usize,
) -> Vec<Ranked> {
    let query = ranker::query(keyword);
    let mut seen = HashSet::new();
    let mut ranked = Vec::with_capacity(ids.len().min(limit.max(1)));
    for (index, id) in ids.iter().enumerate() {
        if !id.is_empty() && !seen.insert(id.as_str()) {
            continue;
        }
        let title = titles.get(index).map(String::as_str).unwrap_or("");
        ranked.push(Ranked {
            index,
            score: query.score(title),
        });
    }
    ranked.sort_by(|left, right| {
        left.score
            .cmp(&right.score)
            .then_with(|| penalty(penalties, left.index).cmp(&penalty(penalties, right.index)))
            .then_with(|| left.index.cmp(&right.index))
    });
    ranked.truncate(limit);
    ranked
}

fn penalty(penalties: &[i32], index: usize) -> i32 {
    penalties.get(index).copied().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    fn indices(ranked: &[Ranked]) -> Vec<usize> {
        ranked.iter().map(|item| item.index).collect()
    }

    #[test]
    fn exact_then_containing_then_unrelated() {
        let titles = strings(&["目标剧特别篇", "完全不同", "目标剧"]);
        let ranked = order(&strings(&["a", "b", "c"]), &titles, "目标剧", &[], 50);
        assert_eq!(vec![2, 0, 1], indices(&ranked));
        assert_eq!(
            vec![0, 30_003, 200_000],
            ranked.iter().map(|item| item.score).collect::<Vec<_>>()
        );
    }

    #[test]
    fn equal_titles_keep_arrival_order() {
        let titles = strings(&["沙丘", "沙丘 2024", "沙丘"]);
        let ids = strings(&["a", "b", "c"]);
        let ranked = order(&ids, &titles, "沙丘", &[], 50);
        assert_eq!(vec![0, 1, 2], indices(&ranked));
    }

    #[test]
    fn a_recently_failing_card_ranks_after_a_healthy_one() {
        let titles = strings(&["沙丘", "沙丘"]);
        let ids = strings(&["a", "b"]);
        let ranked = order(&ids, &titles, "沙丘", &[1, 0], 50);
        assert_eq!(vec![1, 0], indices(&ranked));
    }

    #[test]
    fn a_card_listed_twice_appears_once() {
        let titles = strings(&["沙丘", "沙丘", "沙丘2"]);
        let ids = strings(&["a|1", "a|1", "a|2"]);
        let ranked = order(&ids, &titles, "沙丘", &[], 50);
        assert_eq!(vec![0, 2], indices(&ranked));
    }

    #[test]
    fn unrelated_cards_stay_in_arrival_order() {
        let titles = strings(&["白鹿原", "二次元", "警察使命"]);
        let ranked = order(&strings(&["a", "b", "c"]), &titles, "美颜系统", &[], 50);
        assert_eq!(vec![0, 1, 2], indices(&ranked));
    }

    #[test]
    fn the_limit_is_applied_after_ordering() {
        let titles = strings(&["完全不同", "目标剧", "目标剧2"]);
        let ranked = order(&strings(&["a", "b", "c"]), &titles, "目标剧", &[], 2);
        assert_eq!(vec![1, 2], indices(&ranked));
    }
}
