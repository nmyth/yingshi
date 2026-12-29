//! The line list a detail answer declares: `vod_play_from` and `vod_play_url` split on `$$$`.

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct VodFlag {
    pub flag: String,
    pub url: String,
}

/// Java's `String.split`: trailing empty parts are dropped, middle ones are kept.
fn split_java<'a>(value: &'a str, separator: &str) -> Vec<&'a str> {
    let mut parts: Vec<&str> = value.split(separator).collect();
    while parts.last() == Some(&"") {
        parts.pop();
    }
    parts
}

/// A line is kept only when its name is not blank, it has a URL at the same index and that URL is
/// not empty.
pub fn flags(play_from: &str, play_url: &str) -> Vec<VodFlag> {
    let names = split_java(play_from, "$$$");
    let urls = split_java(play_url, "$$$");
    names
        .iter()
        .enumerate()
        .filter(|(index, name)| {
            !name.trim().is_empty() && *index < urls.len() && !urls[*index].is_empty()
        })
        .map(|(index, name)| VodFlag {
            flag: name.trim().to_string(),
            url: urls[index].to_string(),
        })
        .collect()
}

/// Unrated listings send a bare zero score; that is not a badge.
pub fn remark_label(remarks: &str) -> String {
    let value = remarks.trim();
    if zero_score(value) {
        String::new()
    } else {
        value.to_string()
    }
}

/// The next episode's preload position: the later of line opening and item position, never negative.
pub fn preload_start(opening_ms: i64, position_ms: i64) -> i64 {
    opening_ms.max(position_ms).max(0)
}

fn zero_score(value: &str) -> bool {
    let zeros = value
        .chars()
        .take_while(|&character| character == '0')
        .count();
    if zeros == 0 {
        return false;
    }
    let mut rest = &value[zeros..];
    if let Some(after_dot) = rest.strip_prefix('.') {
        let decimals = after_dot
            .chars()
            .take_while(|&character| character == '0')
            .count();
        if decimals == 0 {
            return false;
        }
        rest = &after_dot[decimals..];
    }
    matches!(rest.trim_start(), "" | "分")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_urls_pair_by_index() {
        assert_eq!(
            vec![
                VodFlag {
                    flag: "A".to_string(),
                    url: "https://a/1".to_string()
                },
                VodFlag {
                    flag: "B".to_string(),
                    url: "https://a/2".to_string()
                }
            ],
            flags("A$$$B", "https://a/1$$$https://a/2")
        );
    }

    #[test]
    fn blank_names_and_empty_urls_are_left_out() {
        assert_eq!(
            vec![VodFlag {
                flag: "A".to_string(),
                url: "https://a/1".to_string()
            }],
            flags(" A $$$ $$$C", "https://a/1$$$$$$")
        );
        assert_eq!(Vec::<VodFlag>::new(), flags("", ""));
        assert_eq!(Vec::<VodFlag>::new(), flags("A$$$B", ""));
    }

    #[test]
    fn a_line_without_its_url_is_left_out() {
        assert_eq!(
            vec![VodFlag {
                flag: "A".to_string(),
                url: "https://a/1".to_string()
            }],
            flags("A$$$B", "https://a/1")
        );
    }

    #[test]
    fn bare_zero_scores_are_hidden() {
        assert_eq!("", remark_label("0"));
        assert_eq!("", remark_label(" 0.0 "));
        assert_eq!("", remark_label("00"));
        assert_eq!("", remark_label("0分"));
        assert_eq!("", remark_label("0.00 分"));
        assert_eq!("", remark_label("000.000"));
        assert_eq!("", remark_label(""));
    }

    #[test]
    fn real_remarks_are_kept() {
        assert_eq!("8.1", remark_label("8.1"));
        assert_eq!("0.5", remark_label("0.5"));
        assert_eq!("10", remark_label("10"));
        assert_eq!("更新至0集", remark_label("更新至0集"));
        assert_eq!("HD中字", remark_label("HD中字"));
        assert_eq!("全59集", remark_label(" 全59集 "));
        assert_eq!("0.", remark_label("0."));
        assert_eq!("0 0", remark_label("0 0"));
    }

    #[test]
    fn preload_start_uses_the_later_non_negative_position() {
        assert_eq!(0, preload_start(i64::MIN, i64::MIN));
        assert_eq!(5_000, preload_start(5_000, i64::MIN));
        assert_eq!(7_000, preload_start(i64::MIN, 7_000));
        assert_eq!(7_000, preload_start(5_000, 7_000));
        assert_eq!(0, preload_start(-5_000, i64::MIN));
    }
}
