//! Palette index for the generated text/poster colours. Java's `String.hashCode()` adds UTF-16
//! code units with wrapping 32-bit arithmetic; the palette arrays themselves stay on Android.

pub fn java_hash(text: &str) -> i32 {
    let mut hash: i32 = 0;
    for unit in text.encode_utf16() {
        hash = hash.wrapping_mul(31).wrapping_add(unit as i32);
    }
    hash
}

pub fn palette_index(key: &str, size: usize) -> usize {
    if size == 0 {
        return 0;
    }
    ((java_hash(key) & i32::MAX) as usize) % size
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ascii_hashes_match_java() {
        assert_eq!(97, java_hash("a"));
        assert_eq!(96_354, java_hash("abc"));
        assert_eq!(99_162_322, java_hash("hello"));
    }

    #[test]
    fn utf16_units_match_java() {
        assert_eq!(792_693, java_hash("影视"));
        assert_eq!(1_772_899, java_hash("😀"));
    }

    #[test]
    fn the_index_is_never_negative() {
        assert_eq!(2, palette_index("a", 19));
        assert_eq!(5, palette_index("abc", 19));
        assert_eq!(11, palette_index("hello", 19));
        assert_eq!(13, palette_index("影视", 19));
        assert_eq!(0, palette_index("anything", 0));
    }
}
