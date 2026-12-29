//! Preferred text-track scoring. Locale parsing stays on Java; these are the ranking rules.

pub const SCORE_EXACT: i32 = 400;
pub const SCORE_SUBTAG: i32 = 300;
pub const SCORE_PRIMARY: i32 = 200;
pub const SCORE_RELATED: i32 = 100;

fn is_tag_prefix(tag: &str, prefix: &str) -> bool {
    tag == prefix || tag.starts_with(prefix) && tag.as_bytes().get(prefix.len()) == Some(&b'-')
}

/// Score a normalized track tag against the normalized preferred locale.
pub fn score(
    preferred: &str,
    preferred_language: &str,
    preferred_chinese: bool,
    preferred_traditional: bool,
    language: &str,
    track_language: &str,
    track_chinese: bool,
    track_traditional: bool,
) -> i32 {
    if language.is_empty() {
        return 0;
    }
    if language == preferred {
        return SCORE_EXACT;
    }
    if preferred_chinese {
        if !track_chinese {
            return 0;
        }
        if language == "zh" {
            return SCORE_PRIMARY;
        }
        return if preferred_traditional == track_traditional {
            SCORE_SUBTAG
        } else {
            SCORE_RELATED
        };
    }
    if preferred_language != track_language {
        return 0;
    }
    if is_tag_prefix(preferred, language) || is_tag_prefix(language, preferred) {
        SCORE_SUBTAG
    } else {
        SCORE_PRIMARY
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_and_exact_matches() {
        assert_eq!(
            0,
            score("en-us", "en", false, false, "", "en", false, false)
        );
        assert_eq!(
            SCORE_EXACT,
            score(
                "zh-hans-cn",
                "zh",
                true,
                false,
                "zh-hans-cn",
                "zh",
                true,
                false
            )
        );
    }

    #[test]
    fn chinese_tracks_score_by_primary_language_and_script() {
        assert_eq!(
            SCORE_PRIMARY,
            score("zh-hans-cn", "zh", true, false, "zh", "zh", true, false)
        );
        assert_eq!(
            SCORE_SUBTAG,
            score(
                "zh-hans-cn",
                "zh",
                true,
                false,
                "zh-hans",
                "zh",
                true,
                false
            )
        );
        assert_eq!(
            SCORE_RELATED,
            score("zh-hans-cn", "zh", true, false, "zh-hant", "zh", true, true)
        );
        assert_eq!(
            0,
            score("zh-hans-cn", "zh", true, false, "en", "en", false, false)
        );
    }

    #[test]
    fn non_chinese_tracks_score_by_language_and_tag_prefix() {
        assert_eq!(
            SCORE_SUBTAG,
            score("en-us", "en", false, false, "en", "en", false, false)
        );
        assert_eq!(
            SCORE_PRIMARY,
            score("en-us", "en", false, false, "en-gb", "en", false, false)
        );
        assert_eq!(
            0,
            score("en-us", "en", false, false, "fr", "fr", false, false)
        );
    }
}
