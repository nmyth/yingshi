//! Episode-range sizing and column selection for the TV and mobile episode grids.

pub const WHOLE: i32 = 50;
pub const SIZE: i32 = 30;
pub const MAX_RANGES: i32 = 12;
const COLUMNS: [i32; 3] = [6, 4, 2];

fn range_count(count: i64, size: i64) -> i64 {
    if count <= 0 {
        0
    } else {
        (count + size - 1) / size
    }
}

/// Returns `(displayed count, range size)` for a line of `count` episodes.
pub fn plan(count: i32) -> (i32, i32) {
    if count <= WHOLE {
        return (count.max(0), count.max(1));
    }
    let mut size = i64::from(SIZE);
    while range_count(i64::from(count), size) > i64::from(MAX_RANGES) {
        size *= 2;
    }
    (count, size as i32)
}

fn label_width(grid_width: i32, columns: i32, gap: i32, card_padding: i32) -> i32 {
    grid_width.wrapping_sub(columns.wrapping_sub(1).wrapping_mul(gap)) / columns - card_padding
}

/// The most columns among 6/4/2 whose card still shows the widest label whole.
pub fn columns(widest_label: i32, grid_width: i32, gap: i32, card_padding: i32) -> i32 {
    for candidate in COLUMNS {
        if label_width(grid_width, candidate, gap, card_padding) >= widest_label {
            return candidate;
        }
    }
    COLUMNS[COLUMNS.len() - 1]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn up_to_fifty_episodes_are_whole() {
        assert_eq!((0, 1), plan(0));
        assert_eq!((0, 1), plan(-5));
        assert_eq!((30, 30), plan(30));
        assert_eq!((50, 50), plan(50));
    }

    #[test]
    fn longer_lines_double_until_twelve_ranges_fit() {
        assert_eq!((51, 30), plan(51));
        assert_eq!((360, 30), plan(360));
        assert_eq!((395, 60), plan(395));
        assert_eq!((530, 60), plan(530));
        assert_eq!((1000, 120), plan(1000));
    }

    #[test]
    fn columns_choose_six_four_or_two_to_fit_the_widest_label() {
        assert_eq!(6, columns(60, 884, 4, 24));
        assert_eq!(6, columns(120, 884, 4, 24));
        assert_eq!(4, columns(121, 884, 4, 24));
        assert_eq!(4, columns(194, 884, 4, 24));
        assert_eq!(2, columns(195, 884, 4, 24));
        assert_eq!(2, columns(900, 884, 4, 24));
    }
}
