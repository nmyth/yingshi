//! Category-scan pacing and follow-up episode identity. These are the integer and name rules
//! behind `DiscoveryScanBudget`, `SourcePageCursor` and `FollowEpisodes`; the cursor's seen-id set,
//! the flag lists and the UI callbacks stay on Android.

use regex::Regex;
use std::sync::OnceLock;

pub const MAX_EMPTY_ROUNDS: i32 = 3;
pub const MAX_PAGES: i32 = 500;

/// `(empty_rounds, paused)` after one page. Only a round that still claims `more` can pause.
pub fn scan_step(empty_rounds: i32, before: i32, after: i32, more: bool) -> (i32, bool) {
    let rounds = if more && after <= before {
        empty_rounds.saturating_add(1)
    } else {
        0
    };
    (rounds, more && rounds >= MAX_EMPTY_ROUNDS)
}

/// `(next, exhausted)` after one raw page. A filtered page still advances because its raw ids
/// exist; a repeated or empty raw page ends the source.
pub fn page_step(
    next: i32,
    exhausted: bool,
    empty: bool,
    added: bool,
    page_count: i32,
) -> (i32, bool) {
    if exhausted {
        return (next, true);
    }
    let done = empty || !added || (page_count > 0 && next >= page_count) || next >= MAX_PAGES;
    (next.saturating_add(1), done)
}

fn number_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(r"(?i)^(?:第)?([0-9]{1,4})(?:集|话|期)?(?:\.(?:mp4|mkv|avi|ts|m3u8))?$").unwrap()
    })
}

fn season_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| Regex::new(r"(?i)^s([0-9]{1,2})e([0-9]{1,4})(?:\b.*)?$").unwrap())
}

fn bracket_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| Regex::new(r"\[[^\]]*\]").unwrap())
}

/// Removes `[...]` markers such as `[1.2GB]` and trims surrounding spaces.
pub fn follow_name(name: &str) -> String {
    bracket_pattern().replace_all(name, "").trim().to_string()
}

/// Stable identity of one episode: number first, then season/episode, then URL, then an
/// index-scoped unknown key so generic same-name files stay distinct.
pub fn follow_key(name: &str, url: &str, unknown: usize) -> String {
    let cleaned = follow_name(name);
    if let Some(caps) = number_pattern().captures(&cleaned) {
        return format!("episode:{}", caps[1].parse::<u32>().unwrap_or(0));
    }
    if let Some(caps) = season_pattern().captures(&cleaned) {
        let season = caps[1].parse::<u32>().unwrap_or(0);
        let episode = caps[2].parse::<u32>().unwrap_or(0);
        return format!("season:{season}:{episode}");
    }
    if !url.is_empty() {
        return format!("url:{url}");
    }
    format!("unknown:{unknown}")
}

/// The longest distinct-episode count across alternate lines.
pub fn follow_total<'a>(lines: impl IntoIterator<Item = &'a [String]>) -> usize {
    lines
        .into_iter()
        .map(|keys| {
            let mut unique = keys.to_vec();
            unique.sort();
            unique.dedup();
            unique.len()
        })
        .max()
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filtered_pages_pause_on_the_third_empty_round() {
        let mut rounds = 0;
        for page in 1..=3 {
            let step = scan_step(rounds, 0, 0, true);
            rounds = step.0;
            assert_eq!(step.1, page == 3);
        }
        assert_eq!(rounds, MAX_EMPTY_ROUNDS);
        assert_eq!(scan_step(0, 0, 0, true), (1, false));
    }

    #[test]
    fn progress_or_the_end_of_the_catalog_resets_the_budget() {
        assert_eq!(scan_step(2, 4, 5, true), (0, false));
        assert_eq!(scan_step(2, 4, 4, false), (0, false));
        assert_eq!(scan_step(9, 0, 0, false), (0, false));
    }

    #[test]
    fn rejected_rows_still_advance_until_the_page_count() {
        assert_eq!(page_step(1, false, false, true, 3), (2, false));
        assert_eq!(page_step(2, false, false, true, 3), (3, false));
        assert_eq!(page_step(3, false, false, true, 3), (4, true));
    }

    #[test]
    fn repeated_empty_and_overlong_pages_end_the_source() {
        assert_eq!(page_step(2, false, false, false, 0), (3, true));
        assert_eq!(page_step(1, false, true, true, 0), (2, true));
        assert_eq!(
            page_step(MAX_PAGES, false, false, true, 0),
            (MAX_PAGES + 1, true)
        );
        assert_eq!(page_step(7, true, true, true, 0), (7, true));
    }

    #[test]
    fn episode_numbers_become_one_identity() {
        assert_eq!(follow_key("第21集", "file-0", 0), "episode:21");
        assert_eq!(follow_key("22", "file-1", 0), "episode:22");
        assert_eq!(follow_key("[1.2GB]22.mp4", "file-2", 0), "episode:22");
        assert_eq!(follow_key("第23集", "file-3", 0), "episode:23");
    }

    #[test]
    fn seasons_keep_their_numbers_and_generic_names_stay_distinct() {
        assert_eq!(follow_key("S01E01", "file-0", 0), "season:1:1");
        assert_eq!(follow_key("s2e10 1080p", "file-1", 0), "season:2:10");
        assert_eq!(follow_key("播放", "file-2", 0), "url:file-2");
        assert_eq!(follow_key("播放", "", 4), "unknown:4");
    }

    #[test]
    fn alternate_lines_report_the_longest_distinct_set() {
        let line_a = vec!["1".to_string(), "2".to_string(), "2".to_string()];
        let line_b = vec!["1".to_string(), "2".to_string(), "3".to_string()];
        assert_eq!(follow_total([line_a.as_slice(), line_b.as_slice()]), 3);
        assert_eq!(follow_total([]), 0);
    }

    #[test]
    fn brackets_are_removed_before_matching() {
        assert_eq!(follow_name("  [1.2GB]22.mp4  "), "22.mp4");
        assert_eq!(follow_name("[x][y]第9集"), "第9集");
        assert_eq!(follow_key("[x][y]第9集", "", 0), "episode:9");
    }
}
