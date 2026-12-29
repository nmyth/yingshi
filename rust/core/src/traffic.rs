//! Traffic meter sampling: bytes-per-second from two KiB counters and millisecond timestamps.

/// Returns the non-negative rate in KiB/s. A zero `last_ms` marks an uninitialized meter.
pub fn sample_kib_per_second(now_rx_kib: i64, last_rx_kib: i64, now_ms: i64, last_ms: i64) -> i64 {
    if last_ms == 0 {
        return 0;
    }
    let elapsed = now_ms.wrapping_sub(last_ms).max(1);
    let delta = now_rx_kib.wrapping_sub(last_rx_kib);
    (delta.wrapping_mul(1_000) / elapsed).max(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_sample_is_zero() {
        assert_eq!(0, sample_kib_per_second(2_048, 0, 5_000, 0));
    }

    #[test]
    fn rate_uses_kib_and_elapsed_milliseconds() {
        assert_eq!(512, sample_kib_per_second(2_048, 1_024, 5_000, 3_000));
        assert_eq!(1_024_000, sample_kib_per_second(2_048, 1_024, 3_000, 3_000));
    }

    #[test]
    fn negative_delta_is_clamped_but_backwards_clock_uses_one_ms() {
        assert_eq!(0, sample_kib_per_second(1_024, 2_048, 5_000, 3_000));
        assert_eq!(1_024_000, sample_kib_per_second(2_048, 1_024, 3_000, 5_000));
    }
}
