//! Poster/subtitle text parsing: declared totals, update progress, episode names from history
//! remarks and file names, ratings, source identity and watched-position formatting. Everything
//! here is plain text; the cards and their views stay on Android.

use std::sync::OnceLock;

use regex::Regex;

fn total_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| {
        Regex::new(
            r"(?:全|共)[ \t\n\x0B\f\r]*0*([1-9][0-9]{0,3})[ \t\n\x0B\f\r]*集|0*([1-9][0-9]{0,3})[ \t\n\x0B\f\r]*集[ \t\n\x0B\f\r]*(?:全|已?完结)",
        )
        .expect("valid total pattern")
    })
}

fn update_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| {
        Regex::new(r"(?:更新(?:至|到)?|更至)[ \t\n\x0B\f\r]*第?[ \t\n\x0B\f\r]*0*([1-9][0-9]{0,3})")
            .expect("valid update pattern")
    })
}

fn episode_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| {
        Regex::new(r"^(?:第[ \t\n\x0B\f\r]*)?0*([1-9][0-9]{0,3})[ \t\n\x0B\f\r]*(?:集|话|期)?$")
            .expect("valid episode pattern")
    })
}

fn noise_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| {
        Regex::new(
            r"^[ \t\n\x0B\f\r]*\[[^\]]*\][ \t\n\x0B\f\r]*|\.(?i:mkv|mp4|ts|avi|rmvb|flv|mov|wmv|m2ts|iso)[ \t\n\x0B\f\r]*$",
        )
        .expect("valid noise pattern")
    })
}

fn score_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| {
        Regex::new(r"^(?:评分[ \t\n\x0B\f\r]*[:：]?[ \t\n\x0B\f\r]*)?([0-9]{1,2}(?:\.[0-9]{1,2})?)[ \t\n\x0B\f\r]*分?$")
            .expect("valid score pattern")
    })
}

/// Java's `String.trim`: only characters at or below U+0020.
fn trim(value: &str) -> &str {
    value.trim_matches(|character: char| character <= ' ')
}

fn total_episodes_at(note: &str) -> Option<String> {
    let found = total_re().captures(note)?;
    let number = found
        .get(1)
        .or_else(|| found.get(2))
        .map(|value| value.as_str())?;
    Some(format!("共{number}集"))
}

fn update_episodes(note: &str) -> Option<String> {
    let mut start = 0;
    while start < note.len() {
        let found = update_re().captures_at(note, start)?;
        let whole = found.get(0).expect("whole match");
        let number = found.get(1).expect("number").as_str();
        // Java's `(?!\d|[pP])` rejects a longer digit run or a quality suffix.
        let blocking = note[whole.end()..]
            .chars()
            .next()
            .map(|value| value.is_ascii_digit() || value == 'p' || value == 'P')
            .unwrap_or(false);
        if !blocking {
            return Some(format!("更新至{number}集"));
        }
        start = whole.start()
            + note[whole.start()..]
                .chars()
                .next()
                .map(char::len_utf8)
                .unwrap_or(1);
    }
    None
}

fn episode_full(note: &str) -> Option<String> {
    let found = episode_re().captures(note)?;
    Some(format!("第{}集", found.get(1).expect("number").as_str()))
}

pub fn total_episodes(remarks: &str) -> String {
    total_episodes_at(trim(remarks)).unwrap_or_default()
}

pub fn episodes(remarks: &str) -> String {
    let note = trim(remarks);
    if let Some(value) = total_episodes_at(note) {
        return value;
    }
    if let Some(value) = update_episodes(note) {
        return value;
    }
    episode_full(note).unwrap_or_default()
}

fn skip_spaces(chars: &[char], mut index: usize) -> usize {
    while index < chars.len() && matches!(chars[index], ' ' | '\t' | '\n' | '\x0B' | '\x0C' | '\r')
    {
        index += 1;
    }
    index
}

fn read_episode_number(chars: &[char], start: usize) -> Option<String> {
    let mut index = skip_spaces(chars, start);
    while index < chars.len() && chars[index] == '0' {
        index += 1;
    }
    if index >= chars.len() || !matches!(chars[index], '1'..='9') {
        return None;
    }
    let begin = index;
    index += 1;
    while index < chars.len() && index - begin < 4 && chars[index].is_ascii_digit() {
        index += 1;
    }
    if index < chars.len() && chars[index].is_ascii_digit() {
        return None;
    }
    Some(chars[begin..index].iter().collect())
}

fn episode_at(chars: &[char], index: usize) -> Option<String> {
    if chars[index] == 's' || chars[index] == 'S' {
        let mut cursor = index + 1;
        let digits = cursor;
        while cursor < chars.len() && cursor - digits < 2 && chars[cursor].is_ascii_digit() {
            cursor += 1;
        }
        if cursor > digits {
            cursor = skip_spaces(chars, cursor);
            if cursor < chars.len() && (chars[cursor] == 'e' || chars[cursor] == 'E') {
                if let Some(number) = read_episode_number(chars, cursor + 1) {
                    return Some(number);
                }
            }
        }
    }
    if (chars[index] == 'e' || chars[index] == 'E')
        && (index == 0 || !chars[index - 1].is_ascii_alphabetic())
    {
        let mut cursor = index + 1;
        if cursor < chars.len() && (chars[cursor] == 'p' || chars[cursor] == 'P') {
            cursor += 1;
        }
        return read_episode_number(chars, cursor);
    }
    None
}

fn file_episode(note: &str) -> Option<String> {
    let chars: Vec<char> = note.chars().collect();
    for index in 0..chars.len() {
        if let Some(number) = episode_at(&chars, index) {
            return Some(number);
        }
    }
    None
}

pub fn history(remarks: &str) -> String {
    let note = trim(remarks);
    let episode = episodes(note);
    if !episode.is_empty() {
        return episode;
    }
    if let Some(number) = file_episode(note) {
        return format!("第{number}集");
    }
    let clean = trim(&noise_re().replace_all(note, "")).to_string();
    if clean.is_empty() {
        return note.to_string();
    }
    let named = episodes(&clean);
    if named.is_empty() {
        clean
    } else {
        named
    }
}

/// Where playback stopped, as `20:19` or `1:02:03`; "" before the first minute or after the end.
pub fn watched(position: i64, duration: i64) -> String {
    if position < 60_000 || (duration > 0 && position >= duration - 10_000) {
        return String::new();
    }
    let seconds = position / 1_000;
    let hours = seconds / 3_600;
    let minutes = seconds / 60 % 60;
    let remainder = seconds % 60;
    if hours > 0 {
        format!("{hours}:{minutes:02}:{remainder:02}")
    } else {
        format!("{minutes:02}:{remainder:02}")
    }
}

fn rating_value(value: &str) -> String {
    let Some(found) = score_re().captures(trim(value)) else {
        return String::new();
    };
    let text = found.get(1).expect("number").as_str();
    let Ok(number) = text.parse::<f64>() else {
        return String::new();
    };
    if number > 0.0 && number <= 10.0 {
        text.to_string()
    } else {
        String::new()
    }
}

fn rating_from_remarks(note: &str) -> String {
    let note = trim(note);
    if note.contains('.') || note.contains("评分") || note.ends_with('分') {
        rating_value(note)
    } else {
        String::new()
    }
}

pub fn rating(remarks: &str, score: &str) -> String {
    let value = rating_value(score);
    if !value.is_empty() {
        return value;
    }
    rating_from_remarks(remarks)
}

pub fn source(name: &str, key: &str) -> String {
    let name = trim(name);
    if !name.is_empty() {
        return name.to_string();
    }
    trim(key).to_string()
}

pub fn text(remarks: &str, score: &str) -> String {
    let note = trim(remarks);
    if let Some(value) = total_episodes_at(note) {
        return value;
    }
    if let Some(value) = update_episodes(note) {
        return value;
    }
    let value = rating_value(score);
    if !value.is_empty() {
        return value;
    }
    rating_from_remarks(note)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ai_cards_only_display_source_declared_totals() {
        assert_eq!("共24集", total_episodes("全24集"));
        assert_eq!("共9集", total_episodes("共09集"));
        assert_eq!("共12集", total_episodes("12集已完结"));
        assert_eq!("共24集", total_episodes("更新至18集 / 共24集"));
        for note in [
            "",
            "更新至18集",
            "第18集",
            "18",
            "8.2分",
            "评分：9.1",
            "完结",
            "全0集",
            "1080P",
            "2026-10-16",
        ] {
            assert_eq!("", total_episodes(note), "{note}");
        }
    }

    #[test]
    fn each_surface_uses_its_own_metadata_meaning() {
        assert_eq!("8.2", rating("更新至18集 / 共24集", "8.2"));
        assert_eq!("共24集", episodes("更新至18集 / 共24集"));
        assert_eq!("", rating("全24集", ""));
        assert_eq!("", episodes("8.2分"));
        assert_eq!("", episodes("1080P"));
        assert_eq!("", episodes("2026-10-14"));
    }

    #[test]
    fn history_names_and_source_identity_survive_missing_configuration() {
        assert_eq!("第1集", history("1"));
        assert_eq!("第3集", history("第03集"));
        assert_eq!("特别篇", history("特别篇"));
        assert_eq!("", history(""));
        assert_eq!("热播", source("", "热播"));
        assert_eq!("真实站源", source("真实站源", "key"));
        assert_eq!("", source("", ""));
    }

    #[test]
    fn history_file_names_show_their_episode() {
        assert_eq!("第1集", history("[1.51GB]S01E01.mkv"));
        assert_eq!("第1集", history("[5.18GB]S01E01.4KHQHDR60FPS.mp4"));
        assert_eq!("第12集", history("某剧.S02E12.2160p.mkv"));
        assert_eq!("第7集", history("EP07"));
        assert_eq!("第4集", history("第4集"));
        assert_eq!("第22集", history("22"));
        assert_eq!("第22集", history("[1.20GB]22.mp4"));
        assert_eq!("第3集", history("03.mkv"));
        assert_eq!("某电影.2023.HEVC", history("[2.10GB]某电影.2023.HEVC.mkv"));
        assert_eq!("HD中字", history("HD中字"));
        assert_eq!("E.T.", history("E.T."));
    }

    #[test]
    fn watched_time_shows_only_meaningful_progress() {
        assert_eq!("20:19", watched(1_219_730, 2_890_000));
        assert_eq!("1:02:03", watched(3_723_000, 7_200_000));
        assert_eq!("", watched(30_000, 2_890_000));
        assert_eq!("", watched(2_885_000, 2_890_000));
        assert_eq!("05:00", watched(300_000, 0));
    }

    #[test]
    fn explicit_total_takes_priority_over_progress_and_rating() {
        assert_eq!("共24集", text("更新至18集 / 共24集", "8.2"));
        assert_eq!("共9集", text("全9集", "7.5"));
        assert_eq!("共12集", text("12集已完结", "8"));
    }

    #[test]
    fn update_count_is_not_reported_as_total() {
        assert_eq!("更新至18集", text("更新至第18集", "7.4"));
        assert_eq!("更新至4集", text("更至04集", ""));
        assert_eq!("更新至8集", text("更新8集", ""));
    }

    #[test]
    fn missing_counts_fall_back_to_the_actual_rating() {
        assert_eq!("7.4", text("完结", "7.4"));
        assert_eq!("6.7", text("6.7 分", ""));
        assert_eq!("8.1", text("评分：8.1", ""));
        assert_eq!("7.0", text("HD", "7.0"));
    }

    #[test]
    fn absent_or_invalid_data_does_not_invent_badges() {
        for note in [
            "HD1080P",
            "2026-07-21",
            "第5集",
            "8",
            "暂无评分",
            "",
            "更新至1080P",
        ] {
            assert_eq!("", text(note, ""), "{note}");
        }
        assert_eq!("", text("", ""));
        assert_eq!("", text("", "0.0"));
        assert_eq!("", text("", "11.2"));
    }
}
