//! Danmaku episode selection: the date and episode-number labels the API returns, plus the
//! playing episode's number. The HTTP client and the danmaku objects stay on Android.

use crate::episode;

fn java_space(character: char) -> bool {
    matches!(
        character,
        ' ' | '\t' | '\n' | '\u{000B}' | '\u{000C}' | '\r'
    )
}

fn chinese_character(character: char) -> bool {
    matches!(
        character,
        '零' | '〇'
            | '一'
            | '二'
            | '两'
            | '三'
            | '四'
            | '五'
            | '六'
            | '七'
            | '八'
            | '九'
            | '十'
            | '百'
    )
}

fn chinese_number(text: &str) -> i32 {
    let digits = "零一二三四五六七八九";
    let mut total = 0;
    let mut current = 0;
    for character in text.chars() {
        let character = match character {
            '〇' => '零',
            '两' => '二',
            other => other,
        };
        if let Some(digit) = digits.chars().position(|known| known == character) {
            current = digit as i32;
        } else if character == '十' {
            total += if current == 0 { 1 } else { current } * 10;
            current = 0;
        } else if character == '百' {
            total += if current == 0 { 1 } else { current } * 100;
            current = 0;
        } else {
            return -1;
        }
    }
    total + current
}

fn digits(chars: &[char], start: usize) -> usize {
    chars[start..]
        .iter()
        .take_while(|character| character.is_ascii_digit())
        .count()
}

fn skip_space(chars: &[char], mut index: usize) -> usize {
    while index < chars.len() && java_space(chars[index]) {
        index += 1;
    }
    index
}

fn first_episode_label(chars: &[char]) -> Option<i32> {
    for index in 0..chars.len() {
        if let Some(number) = episode_after_di(chars, index) {
            return Some(number);
        }
        if let Some(number) = episode_after_ep(chars, index) {
            return Some(number);
        }
        if let Some(number) = episode_before_unit(chars, index) {
            return Some(number);
        }
    }
    None
}

fn episode_after_di(chars: &[char], index: usize) -> Option<i32> {
    if chars[index] != '第' {
        return None;
    }
    let start = skip_space(chars, index + 1);
    if start >= chars.len() {
        return None;
    }
    let (end, number) = if chars[start].is_ascii_digit() {
        let count = digits(chars, start).min(4);
        if count == 0
            || (count == 4 && start + count < chars.len() && chars[start + count].is_ascii_digit())
        {
            return None;
        }
        let text: String = chars[start..start + count].iter().collect();
        (start + count, text.parse().ok()?)
    } else if chinese_character(chars[start]) {
        let count = chars[start..]
            .iter()
            .take_while(|character| chinese_character(**character))
            .count()
            .min(6);
        if count == 0
            || (count == 6
                && start + count < chars.len()
                && chinese_character(chars[start + count]))
        {
            return None;
        }
        let text: String = chars[start..start + count].iter().collect();
        (start + count, chinese_number(&text))
    } else {
        return None;
    };
    let unit = skip_space(chars, end);
    if unit < chars.len() && matches!(chars[unit], '集' | '话' | '話' | '期' | '回') {
        Some(number)
    } else {
        None
    }
}

fn episode_after_ep(chars: &[char], index: usize) -> Option<i32> {
    if index > 0 && chars[index - 1].is_ascii_alphabetic() {
        return None;
    }
    if !matches!(chars[index], 'e' | 'E') {
        return None;
    }
    let mut start = index + 1;
    if start < chars.len() && matches!(chars[start], 'p' | 'P') {
        start += 1;
    }
    start = skip_space(chars, start);
    let zeros = chars[start..]
        .iter()
        .take_while(|character| **character == '0')
        .count();
    let digits_start = start + zeros;
    let count = digits(chars, digits_start).min(4);
    if count == 0 {
        return if zeros > 0 { Some(0) } else { None };
    }
    let end = digits_start + count;
    if count == 4 && end < chars.len() && chars[end].is_ascii_digit() {
        return None;
    }
    let text: String = chars[digits_start..end].iter().collect();
    text.parse().ok()
}

fn episode_before_unit(chars: &[char], index: usize) -> Option<i32> {
    if !chars[index].is_ascii_digit() {
        return None;
    }
    let count = digits(chars, index).min(4);
    if count == 0
        || (count == 4 && index + count < chars.len() && chars[index + count].is_ascii_digit())
    {
        return None;
    }
    let end = index + count;
    let unit = skip_space(chars, end);
    if unit < chars.len() && matches!(chars[unit], '集' | '话' | '話') {
        let text: String = chars[index..end].iter().collect();
        text.parse().ok()
    } else {
        None
    }
}

/// 20261129, 2026-11-29 or 2026年11月29 as 20261129; empty when the text carries no date.
pub fn date(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    for index in 0..chars.len() {
        if index > 0 && chars[index - 1].is_ascii_digit() {
            continue;
        }
        if !(chars[index] == '2'
            && index + 4 <= chars.len()
            && chars[index + 1] == '0'
            && chars[index + 2].is_ascii_digit()
            && chars[index + 3].is_ascii_digit())
        {
            continue;
        }
        let mut cursor = index + 4;
        if cursor < chars.len() && matches!(chars[cursor], '-' | '.' | '/' | '年') {
            cursor += 1;
        }
        if cursor + 2 > chars.len() {
            continue;
        }
        if !matches!(chars[cursor], '0' | '1') || !chars[cursor + 1].is_ascii_digit() {
            continue;
        }
        let month = chars[cursor];
        let month_day = chars[cursor + 1];
        cursor += 2;
        if cursor < chars.len() && matches!(chars[cursor], '-' | '.' | '/' | '月') {
            cursor += 1;
        }
        if cursor + 2 > chars.len() {
            continue;
        }
        if !matches!(chars[cursor], '0' | '1' | '2' | '3') || !chars[cursor + 1].is_ascii_digit() {
            continue;
        }
        let day = chars[cursor];
        let day_digit = chars[cursor + 1];
        let end = cursor + 2;
        if end < chars.len() && chars[end].is_ascii_digit() {
            continue;
        }
        return [
            chars[index],
            chars[index + 1],
            chars[index + 2],
            chars[index + 3],
            month,
            month_day,
            day,
            day_digit,
        ]
        .iter()
        .collect();
    }
    String::new()
}

/// Episode number in 第3集, 第三集, 3集, EP03 or a bare "03"; -1 when there is none.
pub fn episode_number(text: &str) -> i32 {
    let value = text.trim();
    if value.is_empty() {
        return -1;
    }
    if value.len() <= 4 && value.chars().all(|character| character.is_ascii_digit()) {
        return value.parse().unwrap_or(-1);
    }
    let chars: Vec<char> = value.chars().collect();
    first_episode_label(&chars).unwrap_or(-1)
}

/// The playing episode's number: a label this module reads, else the app's general number rule.
pub fn wanted_number(episode: &str) -> i32 {
    let number = episode_number(episode);
    if number >= 0 || episode.is_empty() {
        return number;
    }
    if !date(episode).is_empty() {
        return -1;
    }
    let number = episode::number(episode);
    if number > 0 && number < 10000 {
        number
    } else {
        -1
    }
}

/// The index of the result for the playing episode, -1 when none should be shown.
pub fn pick_index(names: &[String], episode: &str) -> i32 {
    let wanted = wanted_number(episode);
    let mut numbered = 0;
    for (index, name) in names.iter().enumerate() {
        let number = episode_number(name);
        if number < 0 {
            continue;
        }
        if number == wanted {
            return index as i32;
        }
        numbered += 1;
    }
    let wanted_date = date(episode);
    if !wanted_date.is_empty() {
        let mut dated = false;
        for (index, name) in names.iter().enumerate() {
            let name_date = date(name);
            if name_date == wanted_date {
                return index as i32;
            }
            dated |= !name_date.is_empty();
        }
        if dated {
            return -1;
        }
    }
    if numbered == 0 {
        return if names.is_empty() { -1 } else { 0 };
    }
    if wanted < 0 && wanted_date.is_empty() && names.len() == 1 {
        0
    } else {
        -1
    }
}

pub fn pick_json(names_json: &str, episode: &str) -> Result<i32, serde_json::Error> {
    let names: Vec<String> = serde_json::from_str(names_json)?;
    Ok(pick_index(&names, episode))
}

fn number_text(value: i32) -> String {
    if value < 0 {
        "-".to_string()
    } else {
        value.to_string()
    }
}

/// The numbers-only search outcome line.
pub fn outcome(names: &[String], picked: i32, episode: &str) -> String {
    if names.is_empty() {
        return "empty".to_string();
    }
    let wanted = number_text(wanted_number(episode));
    if picked < 0 || picked as usize >= names.len() {
        return format!("unmatched count={} want={}", names.len(), wanted);
    }
    let got = number_text(episode_number(&names[picked as usize]));
    format!("found count={} want={} got={}", names.len(), wanted, got)
}

pub fn outcome_json(
    names_json: &str,
    picked: i32,
    episode: &str,
) -> Result<String, serde_json::Error> {
    let names: Vec<String> = serde_json::from_str(names_json)?;
    Ok(outcome(&names, picked, episode))
}

/// The kept result indices: non-null, non-empty URLs, first URL wins, at most `limit`.
pub fn select_indices(urls: &[Option<String>], limit: usize) -> Vec<usize> {
    let mut seen = std::collections::HashSet::new();
    let mut kept = Vec::new();
    for (index, url) in urls.iter().enumerate() {
        let Some(url) = url else {
            continue;
        };
        if url.is_empty() || !seen.insert(url.as_str()) {
            continue;
        }
        kept.push(index);
        if kept.len() >= limit {
            break;
        }
    }
    kept
}

pub fn select_json(urls_json: &str, limit: usize) -> Result<Vec<usize>, serde_json::Error> {
    let urls: Vec<Option<String>> = serde_json::from_str(urls_json)?;
    Ok(select_indices(&urls, limit))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_are_read_without_adjacent_digits() {
        assert_eq!("20261129", date("2026年11月29日"));
        assert_eq!("20261129", date("2026-11-29"));
        assert_eq!("20261129", date("2026.11.29"));
        assert_eq!("20261129", date("20261129"));
        assert_eq!("20261122", date("某综艺 20261122期"));
        assert_eq!("", date("某片.2026.1080p"));
        assert_eq!("", date("120261129"));
        assert_eq!("", date("2026112"));
        assert_eq!("", date(""));
    }

    #[test]
    fn episode_labels_follow_the_java_pattern() {
        assert_eq!(3, episode_number("第3集"));
        assert_eq!(3, episode_number("第 03 集"));
        assert_eq!(13, episode_number("第十三集"));
        assert_eq!(20, episode_number("第二十话"));
        assert_eq!(7, episode_number("EP07"));
        assert_eq!(12, episode_number("S01E12"));
        assert_eq!(5, episode_number("05"));
        assert_eq!(8, episode_number("某剧 8集"));
        assert_eq!(0, episode_number("EP0000"));
        assert_eq!(-1, episode_number("正片"));
        assert_eq!(-1, episode_number(""));
        assert_eq!(-1, episode_number("[1.51GB]02_4K_HDR.mkv"));
        assert_eq!(-1, episode_number("EP12345"));
        assert_eq!(-1, episode_number("step03"));
    }

    #[test]
    fn wanted_number_falls_back_to_the_general_number_rule() {
        assert_eq!(-1, wanted_number("20261129期"));
        assert_eq!(2, wanted_number("[1.51GB]02_4K_HDR.mkv"));
        assert_eq!(-1, wanted_number("正片"));
        assert_eq!(-1, wanted_number(""));
        assert_eq!(3, wanted_number("第3集"));
    }

    fn names(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn the_playing_episode_is_picked_by_number() {
        let items = names(&["公路求生 第1集", "公路求生 第2集", "公路求生 第3集"]);
        assert_eq!(2, pick_index(&items, "第3集"));
        assert_eq!(1, pick_index(&items, "02"));
        assert_eq!(-1, pick_index(&items, "第9集"));
        assert_eq!(-1, pick_index(&items, "正片"));
        assert_eq!(-1, pick_index(&names(&["公路求生 第1集"]), "第9集"));
    }

    #[test]
    fn results_without_episodes_remain_the_apis_choice() {
        let film = names(&["某电影", "某电影 花絮"]);
        assert_eq!(0, pick_index(&film, "正片"));
        assert_eq!(0, pick_index(&film, "第3集"));
        assert_eq!(0, pick_index(&names(&["某电影 第1集"]), "HD中字"));
    }

    #[test]
    fn a_drive_file_uses_its_number() {
        let items = names(&["某剧 第1集", "某剧 第2集"]);
        assert_eq!(1, pick_index(&items, "[1.51GB]02_4K_HDR.mkv"));
        assert_eq!(-1, pick_index(&items, "[1.51GB]07_4K_HDR.mkv"));
    }

    #[test]
    fn a_variety_show_is_picked_by_date() {
        let items = names(&["某综艺 20261122期", "某综艺 2026-11-29期"]);
        assert_eq!(1, pick_index(&items, "20261129期"));
        assert_eq!(0, pick_index(&items, "2026.11.22"));
        assert_eq!(-1, pick_index(&items, "20261206期"));
    }

    #[test]
    fn json_names_are_parsed_for_the_bridge() {
        assert_eq!(
            1,
            pick_json(r#"["第1集","第2集","第3集"]"#, "第2集").unwrap()
        );
        assert!(pick_json("not json", "第2集").is_err());
    }

    #[test]
    fn the_outcome_line_carries_numbers_only() {
        assert_eq!("empty", outcome(&[], -1, "第3集"));
        let items = names(&["公路求生 第1集", "公路求生 第3集"]);
        assert_eq!("found count=2 want=3 got=3", outcome(&items, 1, "第3集"));
        assert_eq!("unmatched count=2 want=9", outcome(&items, -1, "第9集"));
        assert_eq!(
            "found count=1 want=- got=-",
            outcome(&names(&["某电影"]), 0, "正片")
        );
    }

    #[test]
    fn result_filtering_keeps_first_urls_and_drops_empty_entries() {
        let urls = vec![
            Some("https://a.example/1".to_string()),
            Some("https://a.example/1".to_string()),
            Some(String::new()),
            None,
            Some("https://a.example/2".to_string()),
        ];
        assert_eq!(vec![0, 4], select_indices(&urls, 128));
    }

    #[test]
    fn result_filtering_is_bounded() {
        let urls: Vec<Option<String>> = (0..160)
            .map(|index| Some(format!("https://a.example/{index}")))
            .collect();
        let kept = select_indices(&urls, 128);
        assert_eq!(128, kept.len());
        assert_eq!(127, kept[127]);
    }

    #[test]
    fn result_filtering_json_is_parsed_for_the_bridge() {
        assert_eq!(
            vec![0, 3],
            select_json(r#"["https://a/1","https://a/1","","https://a/2"]"#, 128).unwrap()
        );
        assert!(select_json("not json", 128).is_err());
    }
}
