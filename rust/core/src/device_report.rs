//! Diagnostics payload budget. The device report is base64url JSON in an upload header, so it
//! must stay under one fixed size; the decoder list is the first field to go.

pub const MAX_ENCODED_LENGTH: usize = 8_000;
pub const MAX_DECODERS_PER_TYPE: usize = 4;

pub const FIT_KEEP: i32 = 0;
pub const FIT_DROP_DECODERS: i32 = 1;
pub const FIT_GIVE_UP: i32 = 2;

/// The first over-budget pass drops the decoder list and retries; the retry over budget gives up.
/// A negative stage is treated as the first pass so a caller cannot loop forever.
pub fn fit(stage: i32, encoded_len: usize) -> i32 {
    if encoded_len <= MAX_ENCODED_LENGTH {
        return FIT_KEEP;
    }
    if stage <= 0 {
        FIT_DROP_DECODERS
    } else {
        FIT_GIVE_UP
    }
}

/// One decimal place like `%.1f`; the payload reports magnitudes only.
pub fn format_mb(bytes: i64) -> String {
    format!("{:.1}", bytes as f64 / 1_048_576.0)
}

/// Whether one more decoder name still fits under the per-type list cap.
pub fn decoder_room(count: usize) -> bool {
    count < MAX_DECODERS_PER_TYPE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_payload_at_the_limit_is_kept() {
        assert_eq!(fit(0, MAX_ENCODED_LENGTH), FIT_KEEP);
        assert_eq!(fit(1, MAX_ENCODED_LENGTH), FIT_KEEP);
        assert_eq!(fit(0, 0), FIT_KEEP);
    }

    #[test]
    fn the_first_oversize_pass_drops_decoders_and_the_retry_gives_up() {
        assert_eq!(fit(0, MAX_ENCODED_LENGTH + 1), FIT_DROP_DECODERS);
        assert_eq!(fit(1, MAX_ENCODED_LENGTH + 1), FIT_GIVE_UP);
        assert_eq!(fit(7, MAX_ENCODED_LENGTH + 1), FIT_GIVE_UP);
        assert_eq!(fit(-3, usize::MAX), FIT_DROP_DECODERS);
    }

    #[test]
    fn megabytes_keep_one_decimal_place() {
        assert_eq!(format_mb(0), "0.0");
        assert_eq!(format_mb(1_048_576), "1.0");
        assert_eq!(format_mb(1_572_864), "1.5");
        assert_eq!(format_mb(-1_048_576), "-1.0");
        assert_eq!(format_mb(52_429), "0.1");
    }

    #[test]
    fn a_decoder_list_stops_at_the_cap() {
        assert!(decoder_room(0));
        assert!(decoder_room(MAX_DECODERS_PER_TYPE - 1));
        assert!(!decoder_room(MAX_DECODERS_PER_TYPE));
        assert!(!decoder_room(99));
    }
}
