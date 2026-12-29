//! Search relevance primitives that operate on already-normalized titles: the containment rank,
//! bounded longest-common-substring, the Chinese/ASCII season number and the acceptance rule.
//! Traditional-to-simplified normalization stays in Java because it owns the conversion table.

pub const OVERLAP_LIMIT: usize = 256;

fn is_digit(value: char) -> bool {
    value.is_ascii_digit()
}

pub fn rank(candidate: &str, target: &str) -> i32 {
    if candidate.is_empty() || target.is_empty() {
        return 3;
    }
    if candidate == target {
        return 0;
    }
    let candidate: Vec<char> = candidate.chars().collect();
    let target: Vec<char> = target.chars().collect();
    if target.len() > candidate.len() {
        return 3;
    }
    for offset in 0..=candidate.len() - target.len() {
        if candidate[offset..offset + target.len()] != target[..] {
            continue;
        }
        let end = offset + target.len();
        let extended = end < candidate.len() && is_digit(candidate[end]);
        let prefixed = is_digit(target[0]) && offset > 0 && is_digit(candidate[offset - 1]);
        if !extended && !prefixed {
            return if offset == 0 { 1 } else { 2 };
        }
    }
    3
}

pub fn longest_overlap(candidate: &str, query: &str) -> i32 {
    let candidate: Vec<char> = candidate.chars().take(OVERLAP_LIMIT).collect();
    let query: Vec<char> = query.chars().take(OVERLAP_LIMIT).collect();
    if candidate.is_empty() || query.is_empty() {
        return 0;
    }
    let mut lengths = vec![0usize; query.len() + 1];
    let mut longest = 0usize;
    for left in &candidate {
        for index in (1..=query.len()).rev() {
            lengths[index] = if *left == query[index - 1] {
                lengths[index - 1] + 1
            } else {
                0
            };
            longest = longest.max(lengths[index]);
        }
    }
    longest as i32
}

pub fn season_number(value: &str) -> i32 {
    if !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit()) {
        return value.parse::<i32>().unwrap_or(-1);
    }
    let mut total = 0i32;
    let mut digit = 0i32;
    for character in value.chars() {
        match character {
            '十' | '百' => {
                total += (if digit == 0 { 1 } else { digit })
                    * if character == '十' { 10 } else { 100 };
                digit = 0;
            }
            '两' => digit = 2,
            _ => {
                let index = if character == '〇' {
                    0
                } else {
                    match "零一二三四五六七八九"
                        .chars()
                        .position(|item| item == character)
                    {
                        Some(index) => index as i32,
                        None => return -1,
                    }
                };
                digit = index;
            }
        }
    }
    total + digit
}

pub fn accepts(score: i32) -> bool {
    score < 30 && score % 10 != 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_prefix_and_contained_titles_rank_in_order() {
        assert_eq!(0, rank("沙丘", "沙丘"));
        assert_eq!(1, rank("沙丘国语", "沙丘"));
        assert_eq!(2, rank("高清沙丘", "沙丘"));
        assert_eq!(3, rank("完全不同", "沙丘"));
        assert_eq!(3, rank("", "沙丘"));
        assert_eq!(3, rank("沙丘", ""));
    }

    #[test]
    fn a_shorter_title_cannot_stand_in_for_a_numbered_sequel() {
        assert_eq!(3, rank("沙丘", "沙丘2"));
        assert_eq!(3, rank("沙丘2", "沙丘"));
        assert_eq!(3, rank("庆余年", "庆余年2"));
        assert_eq!(3, rank("11899", "1899"));
        assert_eq!(0, rank("1899", "1899"));
    }

    #[test]
    fn the_longest_common_substring_is_bounded_and_accurate() {
        assert_eq!(4, longest_overlap("美颜系统", "美颜系统开挂大佬"));
        assert_eq!(3, longest_overlap("abcd", "xbcdy"));
        assert_eq!(0, longest_overlap("abc", "xyz"));
        let long = "a".repeat(12_000);
        assert_eq!(OVERLAP_LIMIT as i32, longest_overlap(&long, &long));
    }

    #[test]
    fn ascii_and_chinese_season_numbers_parse_alike() {
        assert_eq!(21, season_number("21"));
        assert_eq!(21, season_number("二十一"));
        assert_eq!(100, season_number("一百"));
        assert_eq!(2, season_number("两"));
        assert_eq!(0, season_number("〇"));
        assert_eq!(10, season_number("十"));
        assert_eq!(12, season_number("十二"));
        assert_eq!(-1, season_number("foo"));
        assert_eq!(0, season_number(""));
    }

    #[test]
    fn only_confident_scores_are_accepted() {
        assert!(accepts(0));
        assert!(accepts(10));
        assert!(accepts(11));
        assert!(accepts(21));
        assert!(!accepts(12));
        assert!(!accepts(22));
        assert!(!accepts(30));
        assert!(accepts(-12));
    }
}
