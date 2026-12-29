//! `Util.substring(text, count)`: drop the last `count` UTF-16 units. Text containing non-BMP
//! characters returns to Java because a code-unit slice can cut a surrogate pair.

pub fn drop_last(text: &str, count: i32) -> Option<String> {
    if count < 0 {
        return None;
    }
    if text.chars().any(|ch| (ch as u32) > 0xFFFF) {
        return None;
    }
    let length = text.chars().count() as i32;
    if length > count {
        Some(text.chars().take((length - count) as usize).collect())
    } else {
        Some(text.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_trailing_unit_is_dropped() {
        assert_eq!(Some("abc".to_string()), drop_last("abc\n", 1));
        assert_eq!(Some("a".to_string()), drop_last("abc", 2));
    }

    #[test]
    fn short_text_is_returned_unchanged() {
        assert_eq!(Some("a".to_string()), drop_last("a", 5));
        assert_eq!(Some("".to_string()), drop_last("", 1));
    }

    #[test]
    fn bmp_text_is_safe() {
        assert_eq!(Some("影视".to_string()), drop_last("影视\n", 1));
    }

    #[test]
    fn surrogates_and_negative_counts_return_to_java() {
        assert_eq!(None, drop_last("😀x", 1));
        assert_eq!(None, drop_last("abc", -1));
    }
}
