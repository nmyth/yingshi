//! Typed search over the short-drama title index. Queries are trimmed, lowercased and space-free;
//! Latin queries match pinyin initials first and full pinyin second, Chinese queries match the
//! title text. The transliterator and the title index stay on Android.

use serde::Deserialize;

#[derive(Clone, Debug, Default, Deserialize)]
pub struct EntryInput {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub initials: Vec<String>,
    #[serde(default)]
    pub pinyin: String,
}

/// Trimmed, lowercase and without literal spaces.
pub fn normalize_query(query: &str) -> String {
    query.trim().to_lowercase().replace(' ', "")
}

/// Every query character is ASCII.
pub fn is_latin(query: &str) -> bool {
    query.chars().all(|c| (c as u32) < 128)
}

/// Index of the query in the text, or -1. Only the sign/zero result is used for ranking.
pub fn position(text: &str, query: &str) -> i32 {
    if text.is_empty() {
        return -1;
    }
    match text.find(query) {
        Some(byte) => text[..byte].chars().count() as i32,
        None => -1,
    }
}

/// First letters of the English words: `twd` for The Walking Dead.
pub fn word_initials(title: &str) -> String {
    title
        .to_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .filter_map(|word| word.chars().next())
        .collect()
}

fn index_of(slots: &[String], query: &str) -> i32 {
    let letters: Vec<char> = query.chars().collect();
    if letters.is_empty() {
        return 0;
    }
    if letters.len() > slots.len() {
        return -1;
    }
    for start in 0..=slots.len() - letters.len() {
        if letters
            .iter()
            .enumerate()
            .all(|(offset, letter)| slots[start + offset].contains(*letter))
        {
            return start as i32;
        }
    }
    -1
}

fn rank(entry: &EntryInput, query: &str, latin: bool) -> i32 {
    if latin {
        let initials = index_of(&entry.initials, query);
        let pinyin = position(&entry.pinyin, query);
        match (initials >= 0, pinyin >= 0) {
            (true, true) => initials.min(pinyin),
            (true, false) => initials,
            (false, true) => pinyin,
            (false, false) => -1,
        }
    } else {
        position(&entry.title.to_lowercase(), query)
    }
}

/// Titles starting with the query first, then titles containing it; order within each group kept.
pub fn match_entries(entries: &[EntryInput], query: &str, limit: usize) -> Vec<String> {
    let query = normalize_query(query);
    if query.is_empty() || limit == 0 {
        return Vec::new();
    }
    let latin = is_latin(&query);
    let mut first = Vec::new();
    let mut rest = Vec::new();
    for entry in entries {
        let at = rank(entry, &query, latin);
        if at == 0 {
            first.push(entry.title.clone());
        } else if at > 0 {
            rest.push(entry.title.clone());
        }
        if first.len() >= limit {
            break;
        }
    }
    first.extend(rest);
    first.truncate(limit);
    first
}

/// What to search for typed letters: the prefix the initials cover, the whole title when the
/// letters spell its pinyin, or None.
pub fn search_term(title: &str, query: &str, initials: &[String], pinyin: &str) -> Option<String> {
    let query = normalize_query(query);
    if title.is_empty() || query.is_empty() {
        return None;
    }
    if index_of(initials, &query) == 0 {
        return Some(crate::title_initials::prefix(title, query.chars().count()));
    }
    if pinyin.starts_with(&query) {
        return Some(title.to_string());
    }
    None
}

/// Initials, full pinyin or English word initials contain the query.
pub fn contains(title: &str, query: &str, initials: &[String], pinyin: &str) -> bool {
    let query = normalize_query(query);
    if title.is_empty() || query.is_empty() {
        return false;
    }
    index_of(initials, &query) >= 0
        || pinyin.contains(&query)
        || word_initials(title).contains(&query)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(title: &str, initials: &[&str], pinyin: &str) -> EntryInput {
        EntryInput {
            title: title.to_string(),
            initials: initials.iter().map(|value| value.to_string()).collect(),
            pinyin: pinyin.to_string(),
        }
    }

    fn cs_entry() -> EntryInput {
        entry("重生之门", &["zcz", "s", "z", "m"], "zhongshengzhimen")
    }

    #[test]
    fn queries_are_trimmed_lowercased_and_space_free() {
        assert_eq!("cs", normalize_query("  C S "));
        assert_eq!("重生", normalize_query(" 重生 "));
        assert!(is_latin("cs2"));
        assert!(!is_latin("重生"));
    }

    #[test]
    fn latin_queries_rank_initials_and_full_pinyin() {
        let entries = vec![cs_entry()];
        assert_eq!(vec!["重生之门"], match_entries(&entries, "cs", 10));
        assert_eq!(vec!["重生之门"], match_entries(&entries, "zs", 10));
        assert_eq!(vec!["重生之门"], match_entries(&entries, "zhongsheng", 10));
        assert!(match_entries(&entries, "sm", 10).is_empty());
    }

    #[test]
    fn titles_starting_with_the_query_come_first() {
        let entries = vec![
            entry(
                "看重生之门",
                &["k", "zcz", "s", "z", "m"],
                "kanzhongshengzhimen",
            ),
            entry("重生之门", &["zcz", "s", "z", "m"], "zhongshengzhimen"),
        ];
        assert_eq!(
            vec!["重生之门", "看重生之门"],
            match_entries(&entries, "cs", 10)
        );
        assert_eq!(vec!["重生之门"], match_entries(&entries, "cs", 1));
    }

    #[test]
    fn chinese_queries_match_title_text() {
        let entries = vec![cs_entry()];
        assert_eq!(vec!["重生之门"], match_entries(&entries, "重生", 10));
        assert!(match_entries(&entries, "长生", 10).is_empty());
    }

    #[test]
    fn search_term_returns_the_prefix_or_the_whole_title() {
        let entry = cs_entry();
        assert_eq!(
            Some("重生".to_string()),
            search_term(&entry.title, "cs", &entry.initials, &entry.pinyin)
        );
        assert_eq!(
            Some("重生之门".to_string()),
            search_term(&entry.title, "zhongsheng", &entry.initials, &entry.pinyin)
        );
        assert_eq!(
            None,
            search_term(&entry.title, "sm", &entry.initials, &entry.pinyin)
        );
    }

    #[test]
    fn contains_accepts_initials_pinyin_and_english_word_initials() {
        let entry = cs_entry();
        assert!(contains(&entry.title, "cs", &entry.initials, &entry.pinyin));
        assert!(contains(
            &entry.title,
            "sheng",
            &entry.initials,
            &entry.pinyin
        ));
        assert!(contains("The Walking Dead", "twd", &[], "thewalkingdead"));
        assert!(!contains(
            &entry.title,
            "sm",
            &entry.initials,
            &entry.pinyin
        ));
    }

    #[test]
    fn word_initials_skip_punctuation_and_keep_digits() {
        assert_eq!("twd", word_initials("The Walking-Dead"));
        assert_eq!("ab", word_initials("A1: B"));
    }
}
