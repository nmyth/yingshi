//! Pure playback decisions: quality-label ranking, the next usable line, and the in-place retry
//! budget. Android still performs the request, switches screens and owns the media3 pipeline.

use serde::{Deserialize, Serialize};

pub const RETRIES: i32 = 2;
pub const REFILL_MS: i64 = 60_000;

fn regex_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\u{000B}' | '\u{000C}' | '\r')
}

fn resolution_value(token: &str) -> Option<i32> {
    match token {
        "4320" => Some(4320),
        "2160" => Some(2160),
        "1440" => Some(1440),
        "1080" => Some(1080),
        "720" => Some(720),
        "576" => Some(576),
        "480" => Some(480),
        "360" => Some(360),
        "240" => Some(240),
        _ => None,
    }
}

/// Finds the largest declared pixel height, matching the Java pattern
/// `(?<![0-9])(4320|2160|1440|1080|720|576|480|360|240)\s*[pi]?(?![0-9])`.
fn scan_resolution(chars: &[char]) -> i32 {
    let mut best = 0;
    let mut index = 0;
    while index < chars.len() {
        if !chars[index].is_ascii_digit() {
            index += 1;
            continue;
        }
        let start = index;
        while index < chars.len() && chars[index].is_ascii_digit() {
            index += 1;
        }
        let token: String = chars[start..index].iter().collect();
        let Some(value) = resolution_value(&token) else {
            continue;
        };
        let mut next = index;
        while next < chars.len() && regex_space(chars[next]) {
            next += 1;
        }
        if next < chars.len() && matches!(chars[next], 'p' | 'i') {
            next += 1;
        }
        if next >= chars.len() || !chars[next].is_ascii_digit() {
            best = best.max(value);
        }
    }
    best
}

/// Matches `(?<![0-9])([248])\s*k(?![a-z0-9])` on the lower-cased label.
fn scan_k(chars: &[char]) -> i32 {
    let mut best = 0;
    for (index, current) in chars.iter().copied().enumerate() {
        if !matches!(current, '2' | '4' | '8') {
            continue;
        }
        if index > 0 && chars[index - 1].is_ascii_digit() {
            continue;
        }
        let mut next = index + 1;
        while next < chars.len() && regex_space(chars[next]) {
            next += 1;
        }
        if next >= chars.len() || chars[next] != 'k' {
            continue;
        }
        let after = next + 1;
        if after < chars.len()
            && (chars[after].is_ascii_digit() || chars[after].is_ascii_lowercase())
        {
            continue;
        }
        let value = match current {
            '8' => 4320,
            '4' => 2160,
            _ => 1440,
        };
        best = best.max(value);
    }
    best
}

fn word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Java's `.*\bhd\b.*` / `.*\bsd\b.*` with Unicode word characters.
fn contains_word(chars: &[char], word: &str) -> bool {
    let needle: Vec<char> = word.chars().collect();
    if needle.is_empty() || chars.len() < needle.len() {
        return false;
    }
    for start in 0..=chars.len() - needle.len() {
        if chars[start..start + needle.len()] != needle {
            continue;
        }
        let before = start == 0 || !word_char(chars[start - 1]);
        let after = start + needle.len() == chars.len() || !word_char(chars[start + needle.len()]);
        if before && after {
            return true;
        }
    }
    false
}

/// Rank one declared quality label. Unknown labels score 0; higher is better.
pub fn rank_quality(label: &str) -> i32 {
    let lowered = label.to_lowercase();
    let text = lowered.trim();
    let chars: Vec<char> = text.chars().collect();

    let resolution = scan_resolution(&chars);
    if resolution > 0 {
        return resolution;
    }
    let k = scan_k(&chars);
    if k > 0 {
        return k;
    }

    if text.contains("uhd") {
        2160
    } else if text.contains("蓝光")
        || text.contains("藍光")
        || text.contains("超清")
        || text.contains("fhd")
        || text.contains("full hd")
    {
        1080
    } else if text.contains("高清") || contains_word(&chars, "hd") {
        720
    } else if text.contains("标清") || text.contains("標清") || contains_word(&chars, "sd") {
        480
    } else if text.contains("流畅") || text.contains("流暢") {
        360
    } else {
        0
    }
}

/// Pick the highest-ranked non-empty label. Ties and unknown labels keep the source default, as
/// the Java implementation did; an empty list still yields position 0.
pub fn highest_quality(labels: &[Option<String>], source_default: i32) -> usize {
    let default = usize::try_from(source_default)
        .ok()
        .filter(|index| *index < labels.len() && labels[*index].is_some());
    let mut best = default;
    let mut score = default
        .map(|index| rank_quality(labels[index].as_deref().unwrap_or_default()))
        .unwrap_or(-1);

    for (index, label) in labels.iter().enumerate() {
        let Some(label) = label else {
            continue;
        };
        let candidate = rank_quality(label);
        if best.is_none() || candidate > score {
            best = Some(index);
            score = candidate;
        }
    }
    best.unwrap_or(0)
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LineInput {
    #[serde(default)]
    pub failed: Vec<bool>,
    #[serde(default)]
    pub needs_login: Vec<bool>,
    #[serde(default)]
    pub lacks_episode: Vec<bool>,
    #[serde(default)]
    pub start: usize,
}

/// Walk once around every line from `start`, skipping failed, login-gated and episode-less lines.
pub fn next_line(input: &LineInput) -> Option<usize> {
    let len = input
        .failed
        .len()
        .min(input.needs_login.len())
        .min(input.lacks_episode.len());
    if len == 0 {
        return None;
    }
    let start = input.start % len;
    for offset in 1..len {
        let index = (start + offset) % len;
        if !input.failed[index] && !input.needs_login[index] && !input.lacks_episode[index] {
            return Some(index);
        }
    }
    None
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RetryInput {
    #[serde(default)]
    pub previous_key: Option<String>,
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub used: i32,
    #[serde(default = "minus_one")]
    pub ready_at: i64,
    #[serde(default)]
    pub now: i64,
    #[serde(default)]
    pub limit: i32,
}

fn minus_one() -> i64 {
    -1
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RetryOutcome {
    pub allowed: bool,
    pub used: i32,
    pub ready_at: i64,
    pub reset: bool,
}

/// One failure against the in-place retry budget. A different request, or a minute of playback
/// since the last READY, starts a fresh budget.
pub fn retry_step(input: &RetryInput) -> RetryOutcome {
    let same_request = input.previous_key.as_deref() == Some(input.key.as_str());
    let refill = input.ready_at >= 0 && input.now - input.ready_at >= REFILL_MS;
    let reset = !same_request || refill;
    let mut used = if reset { 0 } else { input.used };
    let allowed = if used >= input.limit {
        false
    } else {
        used += 1;
        true
    };
    RetryOutcome {
        allowed,
        used,
        ready_at: -1,
        reset,
    }
}

/// The first READY since the last failure starts the refill clock; later ones do not move it.
pub fn retry_ready(current: i64, now: i64) -> i64 {
    if current < 0 {
        now
    } else {
        current
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(items: &[Option<&str>]) -> Vec<Option<String>> {
        items.iter().map(|item| item.map(str::to_string)).collect()
    }

    #[test]
    fn unsorted_labels_choose_the_highest_resolution() {
        assert_eq!(
            2,
            highest_quality(
                &labels(&[Some("标清"), Some("1080P"), Some("4K"), Some("高清")]),
                0
            )
        );
        assert_eq!(
            1,
            highest_quality(&labels(&[Some("2160p HDR"), Some("8K"), Some("2K")]), 0)
        );
    }

    #[test]
    fn named_tiers_and_traditional_labels_are_recognized() {
        assert_eq!(
            1,
            highest_quality(
                &labels(&[Some("標清"), Some("藍光"), Some("高清"), Some("流暢")]),
                0
            )
        );
        assert_eq!(
            2,
            highest_quality(&labels(&[Some("SD"), Some("HD"), Some("Full HD")]), 0)
        );
    }

    #[test]
    fn explicit_resolution_wins_over_marketing_words() {
        assert_eq!(
            1,
            highest_quality(
                &labels(&[Some("超清 720P"), Some("1080p"), Some("4K片源 480p")]),
                0
            )
        );
        assert_eq!(
            1,
            highest_quality(&labels(&[Some("蓝光 720P"), Some("1080p")]), 0)
        );
    }

    #[test]
    fn unknown_and_equal_labels_keep_the_declared_default() {
        assert_eq!(
            1,
            highest_quality(&labels(&[Some("原画"), Some("默认"), Some("线路三")]), 1)
        );
        assert_eq!(
            1,
            highest_quality(&labels(&[Some("1080P AVC"), Some("1080P HEVC")]), 1)
        );
        assert_eq!(0, highest_quality(&labels(&[Some("HDR"), Some("杜比")]), 0));
    }

    #[test]
    fn empty_urls_and_empty_lists_are_safe() {
        assert_eq!(
            2,
            highest_quality(&labels(&[None, Some("标清"), Some("高清")]), 0)
        );
        assert_eq!(0, highest_quality(&[], 0));
        assert_eq!(0, highest_quality(&labels(&[None, None]), -1));
    }

    #[test]
    fn each_episode_uses_its_own_order_and_source_default() {
        assert_eq!(
            1,
            highest_quality(&labels(&[Some("720p"), Some("2160p")]), 0)
        );
        assert_eq!(
            0,
            highest_quality(&labels(&[Some("2160p"), Some("720p")]), 1)
        );
        assert_eq!(0, highest_quality(&labels(&[Some("单一地址")]), 99));
    }

    #[test]
    fn rank_keeps_java_quirks() {
        assert_eq!(1080, rank_quality("1920x1080"));
        assert_eq!(2160, rank_quality("UHD"));
        assert_eq!(720, rank_quality("HD"));
        assert_eq!(480, rank_quality("SD"));
        assert_eq!(0, rank_quality("1080p60"));
        assert_eq!(0, rank_quality("4K60"));
        assert_eq!(360, rank_quality("流畅"));
    }

    #[test]
    fn next_line_wraps_and_skips_unusable_lines() {
        let input = LineInput {
            failed: vec![true, false, false, false],
            needs_login: vec![false, true, false, false],
            lacks_episode: vec![false, false, false, true],
            start: 0,
        };
        assert_eq!(Some(2), next_line(&input));

        let input = LineInput {
            failed: vec![true, true, true],
            needs_login: vec![false, false, false],
            lacks_episode: vec![false, false, false],
            start: 1,
        };
        assert_eq!(None, next_line(&input));

        let input = LineInput {
            failed: vec![false],
            needs_login: vec![false],
            lacks_episode: vec![false],
            start: 0,
        };
        assert_eq!(None, next_line(&input));
    }

    fn retry(
        previous: Option<&str>,
        used: i32,
        ready_at: i64,
        now: i64,
        limit: i32,
    ) -> RetryOutcome {
        retry_step(&RetryInput {
            previous_key: previous.map(str::to_string),
            key: "line".to_string(),
            used,
            ready_at,
            now,
            limit,
        })
    }

    #[test]
    fn a_failing_line_is_retried_twice_then_falls_back() {
        let first = retry(None, 0, -1, 0, RETRIES);
        assert!(first.allowed);
        assert_eq!(1, first.used);
        let second = retry(Some("line"), first.used, first.ready_at, 5_000, RETRIES);
        assert!(second.allowed);
        assert_eq!(2, second.used);
        let third = retry(Some("line"), second.used, second.ready_at, 10_000, RETRIES);
        assert!(!third.allowed);
        assert_eq!(2, third.used);
    }

    #[test]
    fn a_one_retry_limit_stops_after_the_first() {
        let first = retry(None, 0, -1, 0, 1);
        assert!(first.allowed);
        let second = retry(Some("line"), first.used, first.ready_at, 5_000, 1);
        assert!(!second.allowed);
        let third = retry(Some("line"), second.used, second.ready_at, 6_000, RETRIES);
        assert!(third.allowed);
        let fourth = retry(Some("line"), third.used, third.ready_at, 7_000, RETRIES);
        assert!(!fourth.allowed);
    }

    #[test]
    fn another_line_starts_with_full_retries() {
        let first = retry(None, 0, -1, 0, RETRIES);
        let outcome = retry_step(&RetryInput {
            previous_key: Some("line".to_string()),
            key: "backup".to_string(),
            used: first.used,
            ready_at: first.ready_at,
            now: 2_000,
            limit: RETRIES,
        });
        assert!(outcome.allowed);
        assert!(outcome.reset);
        assert_eq!(1, outcome.used);
    }

    #[test]
    fn a_minute_since_the_first_ready_refills_the_budget() {
        let first = retry(None, 0, -1, 0, RETRIES);
        let second = retry(Some("line"), first.used, first.ready_at, 5_000, RETRIES);
        let ready = retry_ready(-1, 7_000);
        let later_ready = retry_ready(ready, 40_000);
        assert_eq!(7_000, later_ready);
        let third = retry(Some("line"), second.used, later_ready, 67_000, RETRIES);
        assert!(third.allowed);
        assert!(third.reset);
        assert_eq!(1, third.used);
        let fourth = retry(Some("line"), third.used, third.ready_at, 70_000, RETRIES);
        assert!(fourth.allowed);
        let fifth = retry(Some("line"), fourth.used, fourth.ready_at, 75_000, RETRIES);
        assert!(!fifth.allowed);
    }
}
