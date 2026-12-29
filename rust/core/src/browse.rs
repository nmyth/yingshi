//! Android TV browse navigation and page slicing decisions.

/// Java's `((current + delta) % count + count) % count` for a positive item count.
pub fn wrap_index(current: i32, delta: i32, count: i32) -> Option<i32> {
    if count <= 0 {
        return None;
    }
    let sum = current.wrapping_add(delta);
    Some((sum % count).wrapping_add(count) % count)
}

/// Half-open item range for a page; `[0, 0]` is an empty page, `None` means Java fallback.
pub fn page_range(page: i32, page_size: i32, size: i32) -> Option<[i32; 2]> {
    if page_size <= 0 || size < 0 {
        return None;
    }
    let from_long = i64::from(page.max(0)) * i64::from(page_size);
    if from_long >= i64::from(size) {
        return Some([0, 0]);
    }
    let from = from_long as i32;
    let end = from.checked_add(page_size)?;
    Some([from, size.min(end)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indices_wrap_in_both_directions_and_after_leaving_the_range() {
        assert_eq!(Some(1), wrap_index(0, 1, 3));
        assert_eq!(Some(2), wrap_index(0, -1, 3));
        assert_eq!(Some(0), wrap_index(8, 1, 3));
        assert_eq!(Some(1), wrap_index(5, -10, 3));
    }

    #[test]
    fn index_addition_uses_java_int_overflow() {
        assert_eq!(Some(4), wrap_index(i32::MAX - 1, 9, 5));
        assert_eq!(None, wrap_index(0, 1, 0));
        assert_eq!(None, wrap_index(0, 1, -3));
    }

    #[test]
    fn pages_clamp_negative_numbers_and_report_an_empty_tail() {
        assert_eq!(Some([0, 2]), page_range(-5, 2, 5));
        assert_eq!(Some([4, 5]), page_range(2, 2, 5));
        assert_eq!(Some([0, 0]), page_range(3, 2, 5));
        assert_eq!(Some([0, 0]), page_range(0, 10, 0));
        assert_eq!(None, page_range(0, 0, 5));
    }

    #[test]
    fn overflowing_page_end_falls_back_instead_of_guessing() {
        assert_eq!(None, page_range(1_073_741_823, 2, i32::MAX));
        assert_eq!(None, page_range(0, 2, -1));
    }
}
