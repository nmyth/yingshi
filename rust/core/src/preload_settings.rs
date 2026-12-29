//! Preload cache settings: bounds and step alignment for size and time.

pub const MIN_THREADS: i32 = 1;
pub const MAX_THREADS: i32 = 10;
pub const MIN_SIZE_MB: i32 = 128;
pub const MAX_SIZE_MB: i32 = 4_096;
pub const STEP_SIZE_MB: i32 = 128;
pub const MIN_TIME_SECONDS: i32 = 20;
pub const MAX_TIME_SECONDS: i32 = 120;
pub const STEP_TIME_SECONDS: i32 = 10;

pub fn threads(value: i32) -> i32 {
    value.clamp(MIN_THREADS, MAX_THREADS)
}

/// Bounds stored size settings without step alignment.
pub fn bounded_size_mb(value: i32) -> i32 {
    value.clamp(MIN_SIZE_MB, MAX_SIZE_MB)
}

/// Bounds stored time settings without step alignment.
pub fn bounded_time_seconds(value: i32) -> i32 {
    value.clamp(MIN_TIME_SECONDS, MAX_TIME_SECONDS)
}

/// Clamp to 128..=4096 MB and align to the nearest 128 MB step.
pub fn size_mb(value: i32) -> i32 {
    let size = value.clamp(MIN_SIZE_MB, MAX_SIZE_MB);
    let steps = ((size - MIN_SIZE_MB) as f32 / STEP_SIZE_MB as f32).round() as i32;
    (MIN_SIZE_MB + steps * STEP_SIZE_MB).clamp(MIN_SIZE_MB, MAX_SIZE_MB)
}

pub fn size_bytes(value: i32) -> i64 {
    i64::from(size_mb(value)) * 1_024 * 1_024
}

/// Clamp to 20..=120 seconds and align to the nearest 10 second step.
pub fn time_seconds(value: i32) -> i32 {
    let seconds = value.clamp(MIN_TIME_SECONDS, MAX_TIME_SECONDS);
    let steps = ((seconds - MIN_TIME_SECONDS) as f32 / STEP_TIME_SECONDS as f32).round() as i32;
    (MIN_TIME_SECONDS + steps * STEP_TIME_SECONDS).clamp(MIN_TIME_SECONDS, MAX_TIME_SECONDS)
}

pub fn duration_ms(value: i32) -> i64 {
    i64::from(time_seconds(value)) * 1_000
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_is_clamped_and_aligned_to_128_mb() {
        assert_eq!(128, size_mb(-5));
        assert_eq!(128, size_mb(191));
        assert_eq!(256, size_mb(192));
        assert_eq!(256, size_mb(200));
        assert_eq!(384, size_mb(384));
        assert_eq!(4096, size_mb(4095));
        assert_eq!(4096, size_mb(9000));
    }

    #[test]
    fn time_is_clamped_and_aligned_to_ten_seconds() {
        assert_eq!(20, time_seconds(0));
        assert_eq!(20, time_seconds(24));
        assert_eq!(30, time_seconds(25));
        assert_eq!(30, time_seconds(34));
        assert_eq!(40, time_seconds(35));
        assert_eq!(120, time_seconds(119));
        assert_eq!(120, time_seconds(500));
    }

    #[test]
    fn threads_are_bounded() {
        assert_eq!(1, threads(-1));
        assert_eq!(5, threads(5));
        assert_eq!(10, threads(99));
    }

    #[test]
    fn stored_bounds_do_not_quantize() {
        assert_eq!(128, bounded_size_mb(-5));
        assert_eq!(200, bounded_size_mb(200));
        assert_eq!(4_096, bounded_size_mb(9_000));
        assert_eq!(20, bounded_time_seconds(0));
        assert_eq!(35, bounded_time_seconds(35));
        assert_eq!(120, bounded_time_seconds(500));
    }

    #[test]
    fn byte_and_millisecond_conversions_use_quantized_values() {
        assert_eq!(268_435_456, size_bytes(200));
        assert_eq!(4_294_967_296, size_bytes(9_000));
        assert_eq!(20_000, duration_ms(0));
        assert_eq!(40_000, duration_ms(35));
        assert_eq!(120_000, duration_ms(500));
    }
}
