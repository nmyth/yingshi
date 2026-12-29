//! Pinyin-initial slots for short-drama title search. A Han character may hold every initial of
//! its common readings, so 重生 matches both `cs` and `zs`. The transliterator callback that gives
//! the main reading stays on Android; this module owns the polyphone table, slot layout, prefix
//! and consecutive-slot match.

use std::collections::HashMap;

/// Extra initials of the other readings of characters common in drama titles.
pub fn other_initial(c: char) -> &'static str {
    match c {
        '重' => "cz",
        '长' => "cz",
        '行' => "xh",
        '还' => "hh",
        '乐' => "ly",
        '传' => "cz",
        '朝' => "cz",
        '降' => "jx",
        '藏' => "cz",
        '调' => "dt",
        '弹' => "dt",
        '着' => "z",
        '了' => "l",
        '都' => "d",
        '便' => "bp",
        '单' => "ds",
        '曾' => "zc",
        '差' => "cc",
        '解' => "jx",
        '仇' => "cq",
        '和' => "h",
        '大' => "d",
        '觉' => "jj",
        '薄' => "b",
        '校' => "xj",
        '区' => "qo",
        '卡' => "kq",
        '落' => "ll",
        '色' => "ss",
        '血' => "xx",
        '会' => "hk",
        '沈' => "sc",
        '召' => "zs",
        '参' => "csc",
        '省' => "sx",
        '奇' => "qj",
        '率' => "ls",
        '柏' => "bb",
        '秘' => "mb",
        '尉' => "wy",
        '盛' => "sc",
        '宿' => "sx",
        '将' => "jq",
        '称' => "c",
        '划' => "h",
        '强' => "qj",
        '好' => "h",
        '种' => "zc",
        _ => "",
    }
}

/// CJK ideographs, compatibility ideographs and the supplementary planes. Mirrors the range of
/// characters Java reports as `UnicodeScript.HAN`.
pub fn is_han(c: char) -> bool {
    matches!(
        c as u32,
        0x2E80..=0x2EFF
            | 0x3005
            | 0x3007
            | 0x3021..=0x3029
            | 0x3038..=0x303B
            | 0x3400..=0x4DBF
            | 0x4E00..=0x9FFF
            | 0xF900..=0xFAFF
            | 0x20000..=0x2FA1F
            | 0x30000..=0x323AF
    )
}

/// One slot per Han/ASCII character: the first letter of the main reading plus every other reading.
pub fn letters(main: &str, other: &str) -> String {
    let mut letters = String::new();
    if let Some(first) = main.chars().next() {
        letters.push(first);
    }
    letters.push_str(other);
    letters
}

/// One slot per Han/ASCII character; punctuation and other scripts are skipped.
pub fn slots(title: &str, readings: &HashMap<char, String>) -> Vec<String> {
    let mut slots = Vec::with_capacity(title.chars().count());
    for c in title.chars() {
        if is_han(c) {
            let main = readings.get(&c).map(String::as_str).unwrap_or("");
            slots.push(letters(main, other_initial(c)));
        } else if c.is_ascii_alphabetic() || c.is_ascii_digit() {
            slots.push(c.to_ascii_lowercase().to_string());
        }
    }
    slots
}

/// The title up to and including the character of its count-th slot.
pub fn prefix(title: &str, count: usize) -> String {
    let mut seen = 0usize;
    for (end, c) in title.char_indices().map(|(i, c)| (i + c.len_utf8(), c)) {
        if is_han(c) || c.is_ascii_alphabetic() || c.is_ascii_digit() {
            seen += 1;
        }
        if seen == count {
            return title[..end].trim().to_string();
        }
    }
    title.to_string()
}

/// First slot where each query letter appears in consecutive slots, or -1.
pub fn index_of(slots: &[String], query: &str) -> i32 {
    let query: Vec<char> = query.chars().collect();
    if query.is_empty() {
        return 0;
    }
    if query.len() > slots.len() {
        return -1;
    }
    for start in 0..=slots.len() - query.len() {
        if query
            .iter()
            .enumerate()
            .all(|(offset, letter)| slots[start + offset].contains(*letter))
        {
            return start as i32;
        }
    }
    -1
}

#[cfg(test)]
mod tests {
    use super::*;

    fn readings(values: &[(&str, &str)]) -> HashMap<char, String> {
        values
            .iter()
            .map(|(han, reading)| (han.chars().next().unwrap(), reading.to_string()))
            .collect()
    }

    fn main_readings() -> HashMap<char, String> {
        readings(&[
            ("重", "zhong"),
            ("生", "sheng"),
            ("之", "zhi"),
            ("门", "men"),
            ("和", "he"),
            ("离", "li"),
            ("后", "hou"),
            ("第", "di"),
        ])
    }

    #[test]
    fn polyphones_match_either_reading() {
        let slots = slots("重生之门", &main_readings());
        assert_eq!(slots, vec!["zcz", "s", "z", "m"]);
        assert_eq!(index_of(&slots, "cs"), 0);
        assert_eq!(index_of(&slots, "zs"), 0);
        assert_eq!(index_of(&slots, "szm"), 1);
        assert_eq!(index_of(&slots, "sm"), -1);
    }

    #[test]
    fn punctuation_is_skipped_and_digits_kept() {
        let slots = slots("和离后，第2季", &main_readings());
        assert_eq!(slots, vec!["hh", "l", "h", "d", "2", ""]);
        assert_eq!(index_of(&slots, "hlhd2"), 0);
        assert_eq!(index_of(&slots, "hlhdd"), -1);
    }

    #[test]
    fn unknown_reading_keeps_its_place() {
        let slots = slots("和X离", &HashMap::new());
        assert_eq!(slots, vec!["h", "x", ""]);
        assert_eq!(index_of(&slots, "hx"), 0);
        assert_eq!(index_of(&slots, "hl"), -1);
    }

    #[test]
    fn prefix_keeps_the_characters_the_initials_cover() {
        assert_eq!(prefix("乡村警察电视剧", 4), "乡村警察");
        assert_eq!(prefix("和离后，第2季", 5), "和离后，第2");
        assert_eq!(prefix("短剧", 1), "短");
        assert_eq!(prefix("短剧", 9), "短剧");
        assert_eq!(prefix("短剧", 0), "短剧");
    }

    #[test]
    fn the_polyphone_table_holds_the_common_extra_readings() {
        assert_eq!(other_initial('重'), "cz");
        assert_eq!(other_initial('参'), "csc");
        assert_eq!(other_initial('行'), "xh");
        assert_eq!(other_initial('生'), "");
    }

    #[test]
    fn han_ranges_cover_basic_and_supplementary_ideographs() {
        assert!(is_han('生'));
        assert!(is_han('龘'));
        assert!(is_han('\u{20000}'));
        assert!(is_han('\u{30000}'));
        assert!(!is_han('A'));
        assert!(!is_han('あ'));
        assert!(!is_han('，'));
    }

    #[test]
    fn an_empty_query_matches_the_first_slot_and_long_queries_miss() {
        let slots = vec!["c".to_string(), "s".to_string()];
        assert_eq!(index_of(&slots, ""), 0);
        assert_eq!(index_of(&slots, "csx"), -1);
        assert_eq!(index_of(&[], "c"), -1);
    }
}
