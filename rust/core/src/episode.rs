//! Episode numbering and selection. The episode objects and their text translation stay on Android;
//! this only decides which candidate a line should use.

use std::sync::OnceLock;

use regex::Regex;
use serde::Serialize;
use std::collections::{HashMap, VecDeque};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Entry {
    pub name: String,
    pub url: String,
}

/// One slot of the refreshed episode list: reuse the episode already in hand (`kept`) and give it
/// the fresh address, or take the freshly parsed one (`fresh`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MergeStep {
    pub kept: Option<usize>,
    pub fresh: Option<usize>,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MergePlan {
    pub steps: Vec<MergeStep>,
    pub playing: Option<usize>,
}

fn bracket_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| Regex::new(r"\[.*?\]|\(.*?\)").expect("valid bracket pattern"))
}

fn year_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| {
        Regex::new(r"(?-u:\b)(?:19|20)[0-9]{2}(?-u:\b)").expect("valid year pattern")
    })
}

fn quality_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| {
        Regex::new(r"2160p|1080p|720p|480p|4k|h26[45]|x26[45]|mp4").expect("valid quality pattern")
    })
}

fn episode_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| {
        Regex::new(r"(?i)(?:ep|第|e|[-. \t\n\x0B\f\r])[ \t\n\x0B\f\r]?([0-9]{1,4})")
            .expect("valid episode pattern")
    })
}

fn season_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| {
        Regex::new(
            r"(?i)(?:^|[^a-zA-Z])s([0-9]{1,2})e[0-9]|第([0-9]{1,2})季|第([一二三四五六七八九十])季",
        )
        .expect("valid season pattern")
    })
}

/// Java's `String.split`: trailing empty parts are dropped, middle ones are kept.
fn split_java<'a>(value: &'a str, separator: &str) -> Vec<&'a str> {
    let mut parts: Vec<&str> = value.split(separator).collect();
    while parts.last() == Some(&"") {
        parts.pop();
    }
    parts
}

/// Mirrors `Flag.setEpisodes`: `#` separates episodes, `$` splits name from address (at the first
/// one only), a blank name becomes the two-digit position.
pub fn entries(urls: &str) -> Vec<Entry> {
    let parts: Vec<&str> = if urls.contains('#') {
        split_java(urls, "#")
    } else {
        vec![urls]
    };
    parts
        .iter()
        .enumerate()
        .map(|(index, part)| {
            let number = format!("{:02}", index + 1);
            match part.split_once('$') {
                Some((name, url)) => Entry {
                    name: if name.is_empty() {
                        number
                    } else {
                        name.trim().to_string()
                    },
                    url: url.to_string(),
                },
                None => Entry {
                    name: number,
                    url: (*part).to_string(),
                },
            }
        })
        .collect()
}

/// Mirrors `Flag.refreshEpisodes`: the n-th episode of a name meets the n-th of the same name, in
/// the source's order even when the list is shown reversed. An episode that is playing keeps its
/// object and place; one the source no longer lists stays at its old position.
pub fn merge(
    kept_names: &[String],
    fresh_names: &[String],
    fresh_urls: &[String],
    playing: Option<usize>,
    rev: bool,
) -> MergePlan {
    let order: Vec<usize> = if rev {
        (0..kept_names.len()).rev().collect()
    } else {
        (0..kept_names.len()).collect()
    };
    let mut queues: HashMap<&str, VecDeque<usize>> = HashMap::new();
    for index in order {
        queues
            .entry(kept_names[index].as_str())
            .or_default()
            .push_back(index);
    }
    let mut steps: Vec<MergeStep> = Vec::with_capacity(fresh_names.len() + 1);
    let mut held = false;
    for (index, name) in fresh_names.iter().enumerate() {
        let old = queues
            .get_mut(name.as_str())
            .and_then(|queue| queue.pop_front());
        if old == playing {
            held = true;
        }
        steps.push(MergeStep {
            kept: old,
            fresh: if old.is_none() { Some(index) } else { None },
            url: fresh_urls.get(index).cloned().unwrap_or_default(),
        });
    }
    if rev {
        steps.reverse();
    }
    let mut position = None;
    if let Some(playing) = playing {
        if held {
            position = steps.iter().position(|step| step.kept == Some(playing));
        } else {
            let at = playing.min(steps.len());
            steps.insert(
                at,
                MergeStep {
                    kept: Some(playing),
                    fresh: None,
                    url: String::new(),
                },
            );
            position = Some(at);
        }
    }
    MergePlan {
        steps,
        playing: position,
    }
}

/// Mirrors `Util.getNumber`: bracketed text and years are dropped, quality tokens are dropped, then
/// the first episode-looking number wins; only digits left over are used last.
pub fn number(text: &str) -> i32 {
    let text = bracket_re().replace_all(text, "");
    let text = year_re().replace_all(&text, "");
    let lower = text.to_lowercase();
    let text = quality_re().replace_all(&lower, "");
    if let Some(found) = episode_re().captures(&text) {
        if let Some(value) = found.get(1) {
            if let Ok(number) = value.as_str().parse::<i32>() {
                return number;
            }
        }
    }
    let digits: String = text.chars().filter(char::is_ascii_digit).collect();
    digits.parse::<i32>().unwrap_or(-1)
}

/// The season a name states (S02E05, 第二季), -1 when it states none.
pub fn season(name: &str) -> i32 {
    let Some(found) = season_re().captures(name) else {
        return -1;
    };
    if let Some(value) = found.get(1) {
        return value.as_str().parse().unwrap_or(-1);
    }
    if let Some(value) = found.get(2) {
        return value.as_str().parse().unwrap_or(-1);
    }
    let Some(target) = found.get(3).and_then(|value| value.as_str().chars().next()) else {
        return -1;
    };
    "一二三四五六七八九十"
        .chars()
        .position(|character| character == target)
        .map(|index| index as i32 + 1)
        .unwrap_or(-1)
}

/// Mirrors `Episode.getScore`: exact name, then the number, then a substring either way.
pub fn score(candidate: &str, candidate_number: i32, wanted: &str, wanted_number: i32) -> i32 {
    score_lower(
        candidate,
        candidate_number,
        &wanted.to_lowercase(),
        wanted_number,
    )
}

fn score_lower(candidate: &str, candidate_number: i32, wanted: &str, wanted_number: i32) -> i32 {
    let candidate = candidate.to_lowercase();
    if candidate == wanted {
        100
    } else if wanted_number != -1 && candidate_number == wanted_number {
        80
    } else if wanted_number == -1
        && wanted.encode_utf16().count() >= 2
        && candidate.contains(wanted)
    {
        70
    } else if wanted_number == -1
        && candidate.encode_utf16().count() >= 2
        && wanted.contains(&candidate)
    {
        60
    } else {
        0
    }
}

/// Mirrors `Flag.same`, then `Flag.nearest` when `nearest` is set: the best name/number match, else
/// the numbered episode closest to the wanted one, preferring the season the remarks state.
pub fn select(names: &[String], numbers: &[i32], remarks: &str, nearest: bool) -> Option<usize> {
    if names.is_empty() {
        return None;
    }
    let wanted_number = number(remarks);
    let wanted_season = season(remarks);
    let wanted = remarks.to_lowercase();
    let mut best: Option<(usize, i32)> = None;
    for (index, name) in names.iter().enumerate() {
        let candidate_number = numbers.get(index).copied().unwrap_or(-1);
        let mut value = score_lower(name, candidate_number, &wanted, wanted_number);
        if value > 0 && wanted_season != -1 && season(name) == wanted_season {
            value += 1;
        }
        if value > 0 && best.map(|(_, previous)| value > previous).unwrap_or(true) {
            best = Some((index, value));
        }
    }
    if let Some((index, _)) = best {
        return Some(index);
    }
    if !nearest || wanted_number < 0 {
        return None;
    }
    let mut pool: Vec<usize> = (0..names.len())
        .filter(|&index| numbers.get(index).copied().unwrap_or(-1) > 0)
        .collect();
    if wanted_season != -1 {
        let same: Vec<usize> = pool
            .iter()
            .copied()
            .filter(|&index| season(&names[index]) == wanted_season)
            .collect();
        if !same.is_empty() {
            pool = same;
        }
    }
    pool.into_iter().min_by_key(|&index| {
        let candidate = numbers.get(index).copied().unwrap_or(-1);
        (
            (i64::from(candidate) - i64::from(wanted_number)).abs(),
            candidate,
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(names: &[&str]) -> (Vec<String>, Vec<i32>) {
        let names: Vec<String> = names.iter().map(|name| name.to_string()).collect();
        let numbers = names.iter().map(|name| number(name)).collect();
        (names, numbers)
    }

    fn strings(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn numbers_ignore_brackets_years_and_quality_marks() {
        assert_eq!(22, number("[1.2GB]22.mp4"));
        assert_eq!(22, number("第22集"));
        assert_eq!(5, number("S02E05"));
        assert_eq!(22, number("庆余年 2021 1080p 第22集"));
        assert_eq!(-1, number("正片"));
        assert_eq!(-1, number(""));
    }

    #[test]
    fn episodes_split_on_hash_and_the_first_dollar() {
        assert_eq!(
            vec![
                Entry {
                    name: "第1集".to_string(),
                    url: "http://a/1".to_string()
                },
                Entry {
                    name: "第2集".to_string(),
                    url: "http://a/2".to_string()
                }
            ],
            entries("第1集$http://a/1#第2集$http://a/2")
        );
        assert_eq!(
            vec![
                Entry {
                    name: "01".to_string(),
                    url: "http://a/1".to_string()
                },
                Entry {
                    name: "02".to_string(),
                    url: "http://a/2".to_string()
                }
            ],
            entries("$http://a/1#http://a/2")
        );
        assert_eq!(
            vec![Entry {
                name: "a".to_string(),
                url: "b$c".to_string()
            }],
            entries("a$b$c")
        );
        assert_eq!(
            vec![Entry {
                name: "01".to_string(),
                url: String::new()
            }],
            entries("")
        );
        assert_eq!(
            vec![
                Entry {
                    name: "01".to_string(),
                    url: "x".to_string()
                },
                Entry {
                    name: "02".to_string(),
                    url: "y".to_string()
                }
            ],
            entries("x#y#")
        );
    }

    #[test]
    fn seasons_read_from_names() {
        assert_eq!(2, season("庆余年.S02E22.mp4"));
        assert_eq!(2, season("第二季 第22集"));
        assert_eq!(3, season("第3季"));
        assert_eq!(-1, season("第22集"));
    }

    #[test]
    fn scores_prefer_names_then_numbers() {
        assert_eq!(100, score("第22集", 22, "第22集", 22));
        assert_eq!(80, score("22", 22, "第22集", 22));
        assert_eq!(70, score("正片 高清", -1, "高清", -1));
        assert_eq!(60, score("高清", -1, "正片 高清", -1));
        assert_eq!(0, score("第21集", 21, "第22集", 22));
        // Java measures length in UTF-16 code units, so one astral character is long enough.
        assert_eq!(70, score("🎬高清", -1, "🎬", -1));
    }

    #[test]
    fn the_same_episode_under_another_name_is_found() {
        let (names, numbers) = line(&["[1.2GB]21.mp4", "[1.2GB]22.mp4", "[1.2GB]23.mp4"]);
        assert_eq!(Some(1), select(&names, &numbers, "第22集", true));
    }

    #[test]
    fn a_missing_episode_lands_on_the_closest_number() {
        let names: Vec<String> = (1..=20).map(|i| format!("第{i}集")).collect();
        let numbers: Vec<i32> = (1..=20).collect();
        assert_eq!(Some(19), select(&names, &numbers, "第22集", true));
        let (names, numbers) = line(&["第1集", "第21集", "第24集"]);
        assert_eq!(Some(1), select(&names, &numbers, "第22集", true));
    }

    #[test]
    fn a_tie_goes_to_the_earlier_episode() {
        let (names, numbers) = line(&["第21集", "第23集"]);
        assert_eq!(Some(0), select(&names, &numbers, "第22集", true));
    }

    #[test]
    fn the_saved_season_comes_first() {
        let (names, numbers) = line(&[
            "庆余年.S01E21.mp4",
            "庆余年.S01E22.mp4",
            "庆余年.S02E21.mp4",
            "庆余年.S02E22.mp4",
        ]);
        assert_eq!(Some(3), select(&names, &numbers, "第二季 第22集", true));
        let (names, numbers) = line(&[
            "庆余年.S01E22.mp4",
            "庆余年.S02E20.mp4",
            "庆余年.S02E21.mp4",
        ]);
        assert_eq!(Some(2), select(&names, &numbers, "S02E25", true));
    }

    #[test]
    fn names_without_numbers_keep_the_old_answer() {
        let (names, numbers) = line(&["正片", "花絮"]);
        assert_eq!(None, select(&names, &numbers, "高清", true));
        assert_eq!(None, select(&names, &numbers, "高清", false));
    }

    #[test]
    fn find_stays_strict_for_same_name_history() {
        let names: Vec<String> = (1..=20).map(|i| format!("第{i}集")).collect();
        let numbers: Vec<i32> = (1..=20).collect();
        assert_eq!(None, select(&names, &numbers, "第22集", false));
    }

    #[test]
    fn merge_keeps_known_episodes_and_takes_the_fresh_address() {
        let kept = strings(&["第1集", "第2集", "第3集"]);
        let fresh = strings(&["第1集", "第2集", "第3集", "第4集"]);
        let urls = strings(&["new/0", "new/1", "new/2", "new/3"]);
        let plan = merge(&kept, &fresh, &urls, Some(1), false);
        assert_eq!(4, plan.steps.len());
        assert_eq!(Some(0), plan.steps[0].kept);
        assert_eq!("new/0", plan.steps[0].url);
        assert_eq!(None, plan.steps[3].kept);
        assert_eq!(Some(3), plan.steps[3].fresh);
        assert_eq!(Some(1), plan.playing);
    }

    #[test]
    fn merge_matches_duplicate_names_in_order() {
        let kept = strings(&["21.mp4", "21.mp4", "22.mp4"]);
        let fresh = strings(&["21.mp4", "21.mp4", "22.mp4"]);
        let urls = strings(&["new/0", "new/1", "new/2"]);
        let plan = merge(&kept, &fresh, &urls, Some(1), false);
        assert_eq!(Some(0), plan.steps[0].kept);
        assert_eq!(Some(1), plan.steps[1].kept);
        assert_eq!("new/1", plan.steps[1].url);
        assert_eq!(Some(1), plan.playing);
    }

    #[test]
    fn merge_reinserts_a_playing_episode_the_source_dropped() {
        let kept = strings(&["第1集", "预告", "第2集"]);
        let fresh = strings(&["第1集", "第2集"]);
        let urls = strings(&["new/0", "new/1"]);
        let plan = merge(&kept, &fresh, &urls, Some(1), false);
        assert_eq!(3, plan.steps.len());
        assert_eq!(Some(0), plan.steps[0].kept);
        assert_eq!(Some(1), plan.steps[1].kept);
        assert_eq!(String::new(), plan.steps[1].url);
        assert_eq!(Some(2), plan.steps[2].kept);
        assert_eq!(Some(1), plan.playing);
    }

    #[test]
    fn merge_keeps_a_reversed_list_reversed() {
        let kept = strings(&["第3集", "第2集", "第1集"]);
        let fresh = strings(&["第1集", "第2集", "第3集", "第4集"]);
        let urls = strings(&["new/0", "new/1", "new/2", "new/3"]);
        let plan = merge(&kept, &fresh, &urls, Some(0), true);
        assert_eq!(4, plan.steps.len());
        assert_eq!(Some(3), plan.steps[0].fresh);
        assert_eq!(Some(0), plan.steps[1].kept);
        assert_eq!("new/2", plan.steps[1].url);
        assert_eq!(Some(1), plan.playing);
    }

    #[test]
    fn merge_into_an_empty_line_just_takes_the_fresh_list() {
        let plan = merge(
            &[],
            &strings(&["第1集", "第2集"]),
            &strings(&["a", "b"]),
            None,
            false,
        );
        assert_eq!(2, plan.steps.len());
        assert_eq!(Some(0), plan.steps[0].fresh);
        assert_eq!(None, plan.playing);
    }
}
