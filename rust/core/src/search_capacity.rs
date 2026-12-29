//! Search lane count: 2 GB-class devices ask four sources at a time, larger ones sixteen.

pub const FULL_MEMORY_BYTES: i64 = 2_560 * 1024 * 1024;
pub const FULL: i32 = 16;
pub const LOW: i32 = 4;

pub fn lanes(total_bytes: i64, low_ram: bool) -> i32 {
    if low_ram || (total_bytes > 0 && total_bytes < FULL_MEMORY_BYTES) {
        LOW
    } else {
        FULL
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_gigabyte_devices_use_the_low_lane_count() {
        assert_eq!(lanes(2_009 * 1024 * 1024, false), LOW);
        assert_eq!(lanes(FULL_MEMORY_BYTES - 1, false), LOW);
        assert_eq!(lanes(4_096 * 1024 * 1024, true), LOW);
    }

    #[test]
    fn larger_devices_use_the_full_lane_count() {
        assert_eq!(lanes(FULL_MEMORY_BYTES, false), FULL);
        assert_eq!(lanes(2_780 * 1024 * 1024, false), FULL);
        assert_eq!(lanes(7_600 * 1024 * 1024, false), FULL);
    }

    #[test]
    fn an_unreadable_memory_value_falls_back_to_full() {
        assert_eq!(lanes(0, false), FULL);
        assert_eq!(lanes(-1, false), FULL);
    }
}
