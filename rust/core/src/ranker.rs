//! Search-title relevance: NFKC, season/installment recognition, quality and isolated-year
//! decorations. Inputs are already converted to simplified Chinese on Android, because that table
//! is a Java resource.

use std::sync::OnceLock;

use regex::{Regex, RegexBuilder};
use unicode_normalization::UnicodeNormalization;

pub const UNRELATED: i32 = 200_000;
const OVERLAP_LIMIT: usize = 256;

fn season_cn_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| {
        Regex::new(r"第([零〇一二两三四五六七八九十百0-9]+)[季部]").expect("valid season pattern")
    })
}

fn season_en_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| {
        RegexBuilder::new(r"(?i)(?:season[ \t\n\x0B\f\r]*|s)([0-9]+)")
            .build()
            .expect("valid season pattern")
    })
}

fn quality_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| {
        RegexBuilder::new(r"(?i)[248]k|(?:480|576|720|1080|1440|2160|4320)[pi]")
            .build()
            .expect("valid quality pattern")
    })
}

fn year_re() -> &'static Regex {
    static VALUE: OnceLock<Regex> = OnceLock::new();
    VALUE.get_or_init(|| Regex::new(r"(?:18|19|20|21)[0-9]{2}").expect("valid year pattern"))
}

#[derive(Debug, Clone, Copy)]
struct Hit {
    start: usize,
    end: usize,
    number: i32,
}

fn season_number(value: &str) -> i32 {
    if !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit()) {
        return value.parse().unwrap_or(-1);
    }
    let mut total = 0;
    let mut digit = 0;
    for character in value.chars() {
        match character {
            '十' => {
                total += if digit == 0 { 1 } else { digit } * 10;
                digit = 0;
            }
            '百' => {
                total += if digit == 0 { 1 } else { digit } * 100;
                digit = 0;
            }
            '两' => digit = 2,
            _ => {
                let index = if character == '〇' {
                    Some(0)
                } else {
                    "零一二三四五六七八九"
                        .chars()
                        .position(|value| value == character)
                };
                match index {
                    Some(index) => digit = index as i32,
                    None => return -1,
                }
            }
        }
    }
    total + digit
}

fn ascii_boundary(source: &str, start: usize, end: usize) -> bool {
    let before = source[..start].chars().next_back();
    let after = source[end..].chars().next();
    !before
        .map(|value| value.is_ascii_alphanumeric())
        .unwrap_or(false)
        && !after
            .map(|value| value.is_ascii_alphanumeric())
            .unwrap_or(false)
}

fn unicode_boundary(source: &str, start: usize, end: usize) -> bool {
    let before = source[..start].chars().next_back();
    let after = source[end..].chars().next();
    !before.map(char::is_alphanumeric).unwrap_or(false)
        && !after.map(char::is_alphanumeric).unwrap_or(false)
}

fn season_hits(source: &str) -> Vec<Hit> {
    let mut hits = Vec::new();
    for found in season_cn_re().captures_iter(source) {
        let whole = found.get(0).expect("whole match");
        let number = found
            .get(1)
            .map(|value| season_number(value.as_str()))
            .unwrap_or(-1);
        hits.push(Hit {
            start: whole.start(),
            end: whole.end(),
            number,
        });
    }
    for found in season_en_re().captures_iter(source) {
        let whole = found.get(0).expect("whole match");
        if !ascii_boundary(source, whole.start(), whole.end()) {
            continue;
        }
        let number = found
            .get(1)
            .map(|value| season_number(value.as_str()))
            .unwrap_or(-1);
        hits.push(Hit {
            start: whole.start(),
            end: whole.end(),
            number,
        });
    }
    hits.sort_by_key(|hit| hit.start);
    let mut merged: Vec<Hit> = Vec::with_capacity(hits.len());
    for hit in hits {
        if merged
            .last()
            .map(|last| hit.start >= last.end)
            .unwrap_or(true)
        {
            merged.push(hit);
        }
    }
    merged
}

/// NFKC, season tokens rewritten to their number, punctuation and spaces removed, lowercase.
pub fn normalize_title(value: &str) -> String {
    if value.is_empty() {
        return String::new();
    }
    let source: String = value.nfkc().collect::<String>().replace('馀', "余");
    let mut rewritten = String::with_capacity(source.len());
    let mut cursor = 0;
    for hit in season_hits(&source) {
        rewritten.push_str(&source[cursor..hit.start]);
        if hit.number > 0 {
            rewritten.push_str(&hit.number.to_string());
        } else {
            rewritten.push_str(&source[hit.start..hit.end]);
        }
        cursor = hit.end;
    }
    rewritten.push_str(&source[cursor..]);
    rewritten
        .chars()
        .filter(|value| value.is_alphanumeric())
        .collect::<String>()
        .to_lowercase()
}

pub fn without_quality(value: &str) -> String {
    let source: String = value.nfkc().collect();
    let mut result = String::with_capacity(source.len());
    let mut cursor = 0;
    for found in quality_re().find_iter(&source) {
        let blocking = source[found.end()..]
            .chars()
            .next()
            .map(|value| value.is_ascii_alphanumeric())
            .unwrap_or(false);
        if blocking {
            continue;
        }
        result.push_str(&source[cursor..found.start()]);
        cursor = found.end();
    }
    result.push_str(&source[cursor..]);
    result
}

fn without_decorations(value: &str, target: &str) -> String {
    let source = without_quality(value);
    let normalized = normalize_title(&source);
    strip_decorations(&source, target, &normalized)
}

/// Removes the isolated years that decorate `source` without naming it. `normalized_source` is the
/// caller's title normalization of `source`, because that step owns the traditional-Chinese table.
pub fn strip_decorations(source: &str, target: &str, normalized_source: &str) -> String {
    let mut result = String::with_capacity(source.len());
    let mut cursor = 0;
    for found in year_re().find_iter(source) {
        if !unicode_boundary(source, found.start(), found.end()) {
            continue;
        }
        if !is_year_decoration(
            source,
            found.start(),
            found.end(),
            found.as_str(),
            target,
            normalized_source,
        ) {
            continue;
        }
        result.push_str(&source[cursor..found.start()]);
        cursor = found.end();
    }
    result.push_str(&source[cursor..]);
    result
}

/// The first isolated year decoration in `source`, if any.
pub fn decorated_year(source: &str, target: &str, normalized_source: &str) -> Option<String> {
    for found in year_re().find_iter(source) {
        if !unicode_boundary(source, found.start(), found.end()) {
            continue;
        }
        if is_year_decoration(
            source,
            found.start(),
            found.end(),
            found.as_str(),
            target,
            normalized_source,
        ) {
            return Some(found.as_str().to_string());
        }
    }
    None
}

fn is_year_decoration(
    source: &str,
    start: usize,
    end: usize,
    year: &str,
    target: &str,
    normalized_source: &str,
) -> bool {
    if target.contains(year) || normalized_source == year {
        return false;
    }
    let before = source[..start].trim();
    let after = source[end..].trim();
    before.is_empty()
        || after.is_empty()
        || (before.ends_with('(') && after.starts_with(')'))
        || (before.ends_with('[') && after.starts_with(']'))
        || (before.ends_with('【') && after.starts_with('】'))
}

fn rank(candidate: &str, target: &str) -> i32 {
    let candidate: Vec<char> = candidate.chars().collect();
    let target: Vec<char> = target.chars().collect();
    if candidate.is_empty() || target.is_empty() {
        return 3;
    }
    if candidate == target {
        return 0;
    }
    if candidate.len() < target.len() {
        return 3;
    }
    for offset in 0..=candidate.len() - target.len() {
        if candidate[offset..offset + target.len()] != target[..] {
            continue;
        }
        let end = offset + target.len();
        let extended = end < candidate.len() && candidate[end].is_numeric();
        let prefixed = target[0].is_numeric() && offset > 0 && candidate[offset - 1].is_numeric();
        if !extended && !prefixed {
            return if offset == 0 { 1 } else { 2 };
        }
    }
    3
}

fn longest_overlap(candidate: &str, query: &str) -> usize {
    let candidate: Vec<char> = candidate.chars().take(OVERLAP_LIMIT).collect();
    let query: Vec<char> = query.chars().take(OVERLAP_LIMIT).collect();
    let mut lengths = vec![0usize; query.len() + 1];
    let mut longest = 0;
    for value in &candidate {
        for index in (1..=query.len()).rev() {
            lengths[index] = if *value == query[index - 1] {
                lengths[index - 1] + 1
            } else {
                0
            };
            longest = longest.max(lengths[index]);
        }
    }
    longest
}

fn utf16_len(value: &str) -> i32 {
    value.encode_utf16().count() as i32
}

pub struct Query {
    title: String,
}

pub fn query(value: &str) -> Query {
    Query {
        title: normalize_title(value),
    }
}

/// One candidate against one query, for callers that score a list item by item.
pub fn score(title: &str, keyword: &str) -> i32 {
    query(keyword).score(title)
}

impl Query {
    /// Lower is more relevant; equal titles keep the source's arrival order.
    pub fn score(&self, candidate_title: &str) -> i32 {
        let original = normalize_title(candidate_title);
        if self.title.is_empty() || original.is_empty() {
            return UNRELATED;
        }
        if original == self.title {
            return 0;
        }
        let candidate = normalize_title(&without_decorations(candidate_title, &self.title));
        if candidate == self.title {
            return 0;
        }
        let installment = self.added_installment(&candidate, candidate_title);
        if installment > 0 {
            return 10_000 + installment;
        }
        let canonical_full = rank(&candidate, &self.title);
        let full = canonical_full.min(rank(&original, &self.title));
        if full < 3 {
            let chosen = if canonical_full == full {
                &candidate
            } else {
                &original
            };
            return full * 10_000
                + 20_000
                + (utf16_len(chosen) - utf16_len(&self.title)).min(9_999);
        }
        let overlap = longest_overlap(&candidate, &self.title);
        if overlap < self.title.chars().count().min(2) {
            return UNRELATED;
        }
        50_000
            + (OVERLAP_LIMIT - overlap) as i32 * 256
            + (utf16_len(&candidate) - utf16_len(&self.title))
                .abs()
                .min(255)
    }

    pub fn related(&self, candidate_title: &str) -> bool {
        self.score(candidate_title) < 50_000
    }

    fn added_installment(&self, candidate: &str, raw_candidate: &str) -> i32 {
        let mut best = i32::MAX;
        let candidate: Vec<char> = candidate.chars().collect();
        let title: Vec<char> = self.title.chars().collect();
        if title.is_empty() {
            return -1;
        }
        if !title[title.len() - 1].is_numeric() {
            if candidate.len() < title.len() {
                return -1;
            }
            for offset in 0..=candidate.len() - title.len() {
                if candidate[offset..offset + title.len()] != title[..] {
                    continue;
                }
                if title[0].is_numeric() && offset > 0 && candidate[offset - 1].is_numeric() {
                    continue;
                }
                let start = offset + title.len();
                let mut end = start;
                while end < candidate.len() && candidate[end].is_numeric() {
                    end += 1;
                }
                if end == start {
                    continue;
                }
                let value: String = candidate[start..end].iter().collect();
                let number = season_number(&value);
                if number > 0 && number <= 999 {
                    best = best.min(number);
                }
            }
        } else {
            let source: String = raw_candidate.nfkc().collect();
            for hit in season_hits(&source) {
                let prefix = normalize_title(&source[..hit.start]);
                if rank(&prefix, &self.title) >= 3 {
                    continue;
                }
                if hit.number > 0 && hit.number <= 999 {
                    best = best.min(hit.number);
                }
            }
        }
        if best == i32::MAX {
            -1
        } else {
            best
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn related_means_the_title_its_installment_or_containing_it() {
        let term = query("乡村警察");
        assert!(term.related("乡村警察"));
        assert!(term.related("乡村警察2"));
        assert!(term.related("[李清娥]乡村警察故事"));
        assert!(!term.related("乡村爱情"));
        assert!(!term.related("警察使命"));
    }

    #[test]
    fn normalizes_punctuation_and_full_width() {
        assert_eq!(
            0,
            rank(
                &normalize_title("  流浪地球（2） "),
                &normalize_title("流浪地球(2)")
            )
        );
        assert_eq!("a", normalize_title("Ａ"));
        assert_eq!(0, query("庆余年第二季").score("庆余年 第２季"));
    }

    #[test]
    fn shorter_title_cannot_stand_in_for_a_sequel() {
        assert_eq!(
            3,
            rank(&normalize_title("庆余年"), &normalize_title("庆余年第二季"))
        );
        assert_eq!(
            3,
            rank(
                &normalize_title("庆余年第一季"),
                &normalize_title("庆余年第二季")
            )
        );
        assert_eq!(
            3,
            rank(&normalize_title("庆余年20"), &normalize_title("庆余年2"))
        );
        assert_eq!(
            3,
            rank(
                &normalize_title("高清 庆余年20"),
                &normalize_title("庆余年第二季")
            )
        );
        assert_eq!(
            3,
            rank(
                &normalize_title("更新 庆余年12"),
                &normalize_title("庆余年第一季")
            )
        );
        assert_eq!(3, rank(&normalize_title("11899"), &normalize_title("1899")));
    }

    #[test]
    fn season_aliases_match() {
        for title in ["庆余年2", "庆余年 第２季", "庆余年S02", "庆余年 Season 2"] {
            assert_eq!(0, query("庆余年第二季").score(title), "{title}");
        }
        assert_eq!(
            0,
            rank(
                &normalize_title("目标 第二十一季"),
                &normalize_title("目标S21")
            )
        );
        assert_eq!(
            3,
            rank(&normalize_title("1代宗师"), &normalize_title("一代宗师"))
        );
    }

    #[test]
    fn edition_quality_does_not_become_an_added_installment() {
        let movie = query("沙丘");
        for title in [
            "沙丘国语",
            "沙丘 高清版",
            "沙丘4K",
            "沙丘 1080p",
            "沙丘 4K国语",
        ] {
            assert!(movie.score(title) < 50_000, "{title}");
        }
        let second = query("沙丘2");
        for title in [
            "沙丘2 4K",
            "沙丘2 1080p",
            "沙丘第二部 (2024) 4K",
            "高清沙丘2-4K",
        ] {
            assert!(second.score(title) < 50_000, "{title}");
        }
        assert!(second.score("沙丘20 4K") >= 50_000);
        assert!(movie.score("沙丘 4K") < movie.score("沙丘第二部"));
    }

    #[test]
    fn manual_search_orders_sequels_naturally() {
        let term = query("美颜系统开挂大佬全跪下");
        let mut titles = [
            "白鹿原",
            "白鹿原2017",
            "二次元",
            "美颜系统开挂大佬全跪下第3部",
            "美颜系统开挂",
            "美颜系统开挂大佬全跪下第10部",
            "美颜系统开挂，大佬全跪下",
            "美颜系统开挂大佬全跪下第2部",
        ]
        .map(str::to_string);
        titles.sort_by_key(|title| term.score(title));
        assert_eq!(
            vec![
                "美颜系统开挂，大佬全跪下",
                "美颜系统开挂大佬全跪下第2部",
                "美颜系统开挂大佬全跪下第3部",
                "美颜系统开挂大佬全跪下第10部",
                "美颜系统开挂",
                "白鹿原",
                "白鹿原2017",
                "二次元",
            ],
            titles
        );
    }

    #[test]
    fn manual_search_orders_numeric_work_seasons() {
        for title in ["1899", "3%"] {
            let term = query(title);
            let mut titles = [format!("{title}第3季"), format!("{title}第2季")];
            titles.sort_by_key(|value| term.score(value));
            assert_eq!(
                vec![format!("{title}第2季"), format!("{title}第3季")],
                titles
            );
            assert!(
                term.score(&format!("{title}第2季")) < term.score(&format!("{title}20")),
                "{title}"
            );
        }
    }

    #[test]
    fn picture_quality_and_isolated_years_are_not_sequels() {
        let term = query("沙丘");
        for title in ["沙丘 4K", "沙丘 1080p", "沙丘 (2024)", "沙丘【2024】 4K"] {
            assert_eq!(term.score("沙丘"), term.score(title), "{title}");
        }
        assert!(term.score("沙丘 4K") < term.score("沙丘第二部"));
        assert!(term.score("沙丘第二部") < term.score("沙丘第三部"));
        assert_eq!(0, query("1899").score("1899 (2022) 1080p"));
        assert_eq!(0, query("2001太空漫游").score("2001 太空漫游 4K"));
    }

    #[test]
    fn numbered_title_does_not_treat_twenty_as_part_two() {
        let term = query("庆余年2");
        assert_eq!(0, term.score("庆余年第二季"));
        assert!(term.score("庆余年2 国语") < term.score("庆余年20"));
        assert!(term.score("庆余年20") >= 50_000);
        assert!(term.score("庆余年20 4K") >= 50_000);
        assert!(query("1899").score("11899") >= 50_000);
    }

    #[test]
    fn longest_partial_title_beats_a_shorter_one() {
        let term = query("美颜系统开挂大佬全跪下");
        assert!(term.score("美颜系统开挂番外特别加长版附加剧情") < term.score("美颜系统"));
        assert!(term.score("美颜系统") < term.score("美开颜挂系佬统全"));
    }

    #[test]
    fn equal_titles_with_year_decorations_keep_arrival_order() {
        let term = query("沙丘");
        for title in ["沙丘 (2024) 4K", "沙丘", "沙丘【2021】", "沙丘 2023"] {
            assert_eq!(0, term.score(title), "{title}");
        }
    }

    #[test]
    fn pathological_titles_stay_bounded() {
        let query_title = "a".repeat(12_000) + "共同结尾";
        let candidate = "b".repeat(12_000) + "共同结尾";
        let term = query(&query_title);
        assert_eq!(term.score("完全不同"), term.score(&candidate));
        assert_eq!(0, term.score(&query_title));
    }

    #[test]
    fn quality_tokens_strip_only_at_an_ascii_boundary() {
        assert_eq!("沙丘  ", without_quality("沙丘 4K 2160p"));
        assert_eq!("蓝光", without_quality("８Ｋ蓝光"));
        assert_eq!("720p1", without_quality("720p1"));
        assert_eq!("沙丘[]", without_quality("沙丘[4K]"));
    }

    #[test]
    fn isolated_years_strip_without_touching_the_title_year() {
        assert_eq!("沙丘 ", strip_decorations("沙丘 2024", "沙丘", "沙丘2024"));
        assert_eq!(
            "沙丘 ()",
            strip_decorations("沙丘 (2024)", "沙丘", "沙丘2024")
        );
        assert_eq!("2024", strip_decorations("2024", "沙丘", "2024"));
        assert_eq!(
            "沙丘2024版",
            strip_decorations("沙丘2024版", "沙丘", "沙丘2024版")
        );
        assert_eq!(
            "沙丘2024",
            strip_decorations("沙丘2024", "沙丘2024", "沙丘2024")
        );
    }

    #[test]
    fn the_first_isolated_year_is_reported() {
        assert_eq!(
            Some("2024".to_string()),
            decorated_year("沙丘 (2024)", "沙丘", "沙丘2024")
        );
        assert_eq!(None, decorated_year("沙丘2024版", "沙丘", "沙丘2024版"));
        assert_eq!(None, decorated_year("2024", "沙丘", "2024"));
    }
}
