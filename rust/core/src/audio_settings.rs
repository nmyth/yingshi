//! Audio effect bounds and channel-mode decisions.

pub const PRESET_OFF: i32 = 0;
pub const PRESET_NATURAL: i32 = 1;
pub const PRESET_VOCAL: i32 = 2;
pub const PRESET_CINEMA: i32 = 3;
pub const PRESET_BASS: i32 = 4;
pub const PRESET_TREBLE: i32 = 5;
pub const PRESET_POP: i32 = 6;
pub const PRESET_ROCK: i32 = 7;
pub const PRESET_DANCE: i32 = 8;
pub const PRESET_ELECTRONIC: i32 = 9;
pub const PRESET_HIPHOP: i32 = 10;
pub const PRESET_JAZZ: i32 = 11;
pub const PRESET_CLASSICAL: i32 = 12;
pub const PRESET_CUSTOM: i32 = 13;
pub const CHANNEL_AUTO: i32 = 0;
pub const CHANNEL_STEREO: i32 = 1;
pub const CHANNEL_MONO: i32 = 2;
pub const CHANNEL_REVERSE: i32 = 3;
pub const MIN_STABILITY: i32 = 0;
pub const MAX_STABILITY: i32 = 100;
pub const MIN_DIALOGUE: i32 = 0;
pub const MAX_DIALOGUE: i32 = 100;
pub const MIN_BOOST: i32 = 0;
pub const MAX_BOOST: i32 = 1_200;
pub const MIN_PREAMP: i32 = -1_200;
pub const MAX_PREAMP: i32 = 0;
pub const MIN_CENTER_GAIN: i32 = 0;
pub const MAX_CENTER_GAIN: i32 = 1_200;
pub const MIN_BALANCE: i32 = -100;
pub const MAX_BALANCE: i32 = 100;

pub fn preset(value: i32) -> i32 {
    value.clamp(PRESET_OFF, PRESET_CUSTOM)
}

pub fn stability(value: i32) -> i32 {
    value.clamp(MIN_STABILITY, MAX_STABILITY)
}

pub fn dialogue(value: i32) -> i32 {
    value.clamp(MIN_DIALOGUE, MAX_DIALOGUE)
}

pub fn boost(value: i32) -> i32 {
    value.clamp(MIN_BOOST, MAX_BOOST)
}

pub fn preamp(value: i32) -> i32 {
    value.clamp(MIN_PREAMP, MAX_PREAMP)
}

pub fn center_gain(value: i32) -> i32 {
    value.clamp(MIN_CENTER_GAIN, MAX_CENTER_GAIN)
}

pub fn balance(value: i32) -> i32 {
    value.clamp(MIN_BALANCE, MAX_BALANCE)
}

pub fn channel_mode(value: i32) -> i32 {
    value.clamp(CHANNEL_AUTO, CHANNEL_REVERSE)
}

pub fn channel_is_auto(mode: i32) -> bool {
    channel_mode(mode) == CHANNEL_AUTO
}

pub fn channel_can_balance(mode: i32) -> bool {
    channel_mode(mode) != CHANNEL_MONO
}

pub fn channel_count_available(channel_count: i32) -> bool {
    (2..=8).contains(&channel_count)
}

pub fn channel_available(mode: i32, channel_count: i32) -> bool {
    if !channel_count_available(channel_count) {
        return false;
    }
    match channel_mode(mode) {
        CHANNEL_STEREO => channel_count > 2,
        CHANNEL_AUTO | CHANNEL_MONO | CHANNEL_REVERSE => true,
        _ => false,
    }
}

pub fn channel_resolve(mode: i32, channel_count: i32) -> i32 {
    let resolved = channel_mode(mode);
    if channel_available(resolved, channel_count) {
        resolved
    } else {
        CHANNEL_AUTO
    }
}

pub fn channel_can_clip(mode: i32, channel_count: i32) -> bool {
    let resolved = channel_mode(mode);
    if !channel_available(resolved, channel_count) {
        return false;
    }
    match resolved {
        CHANNEL_MONO => channel_count > 1,
        CHANNEL_STEREO | CHANNEL_REVERSE => channel_count > 2,
        _ => false,
    }
}

/// Effective preamp after the configured clamp and compensation for the largest positive band.
pub fn effective_preamp(preamp: i32, levels: &[i16]) -> i32 {
    let value = preamp.clamp(MIN_PREAMP, MAX_PREAMP);
    let max_level = levels.iter().copied().max().unwrap_or(0).max(0) as i32;
    value - max_level
}

/// Balance is zero when the channel mode cannot balance, otherwise bounded to -100..=100.
pub fn effective_balance(balance: i32, mode: i32) -> i32 {
    if !channel_can_balance(mode) {
        0
    } else {
        balance.clamp(MIN_BALANCE, MAX_BALANCE)
    }
}

pub fn has_positive_band_gain(levels: &[i16]) -> bool {
    levels.iter().any(|level| *level > 0)
}

/// `[effectiveBalance, effectivePreamp, positiveBandGain]` in one policy call.
pub fn effect_derived(balance: i32, mode: i32, preamp: i32, levels: &[i16]) -> [i32; 3] {
    [
        effective_balance(balance, mode),
        effective_preamp(preamp, levels),
        i32::from(has_positive_band_gain(levels)),
    ]
}

pub fn preset_levels(
    preset: i32,
    min_level: i32,
    max_level: i32,
    center_milli_hz: &[i32],
) -> Vec<i16> {
    center_milli_hz
        .iter()
        .map(|milli_hz| {
            let hz = *milli_hz / 1_000;
            preset_gain(preset, hz).clamp(min_level, max_level) as i16
        })
        .collect()
}

fn preset_gain(preset_value: i32, hz: i32) -> i32 {
    match preset(preset_value) {
        PRESET_NATURAL => natural(hz),
        PRESET_VOCAL => vocal(hz),
        PRESET_CINEMA => cinema(hz),
        PRESET_BASS => bass(hz),
        PRESET_TREBLE => treble(hz),
        PRESET_POP => pop(hz),
        PRESET_ROCK => rock(hz),
        PRESET_DANCE => dance(hz),
        PRESET_ELECTRONIC => electronic(hz),
        PRESET_HIPHOP => hiphop(hz),
        PRESET_JAZZ => jazz(hz),
        PRESET_CLASSICAL => classical(hz),
        _ => 0,
    }
}

fn natural(hz: i32) -> i32 {
    if hz < 160 {
        80
    } else if hz < 500 {
        40
    } else if hz < 2_000 {
        0
    } else if hz < 6_000 {
        80
    } else {
        60
    }
}

fn pop(hz: i32) -> i32 {
    if hz < 160 {
        260
    } else if hz < 500 {
        100
    } else if hz < 2_000 {
        80
    } else if hz < 6_000 {
        280
    } else {
        220
    }
}

fn rock(hz: i32) -> i32 {
    if hz < 160 {
        380
    } else if hz < 600 {
        140
    } else if hz < 2_500 {
        60
    } else if hz < 7_000 {
        340
    } else {
        260
    }
}

fn classical(hz: i32) -> i32 {
    if hz < 160 {
        40
    } else if hz < 800 {
        100
    } else if hz < 3_000 {
        140
    } else if hz < 9_000 {
        220
    } else {
        100
    }
}

fn cinema(hz: i32) -> i32 {
    if hz < 120 {
        460
    } else if hz < 500 {
        220
    } else if hz < 2_500 {
        -80
    } else if hz < 7_000 {
        180
    } else {
        300
    }
}

fn vocal(hz: i32) -> i32 {
    if hz < 160 {
        -180
    } else if hz < 600 {
        -80
    } else if hz < 1_500 {
        140
    } else if hz < 5_000 {
        340
    } else {
        100
    }
}

fn bass(hz: i32) -> i32 {
    if hz < 120 {
        600
    } else if hz < 300 {
        460
    } else if hz < 700 {
        180
    } else if hz < 2_500 {
        -120
    } else {
        -40
    }
}

fn jazz(hz: i32) -> i32 {
    if hz < 120 {
        140
    } else if hz < 500 {
        160
    } else if hz < 1_800 {
        120
    } else if hz < 6_000 {
        260
    } else {
        140
    }
}

fn dance(hz: i32) -> i32 {
    if hz < 120 {
        560
    } else if hz < 300 {
        400
    } else if hz < 1_200 {
        -160
    } else if hz < 5_000 {
        220
    } else {
        400
    }
}

fn electronic(hz: i32) -> i32 {
    if hz < 120 {
        440
    } else if hz < 500 {
        140
    } else if hz < 2_200 {
        -120
    } else if hz < 7_000 {
        280
    } else {
        520
    }
}

fn hiphop(hz: i32) -> i32 {
    if hz < 120 {
        600
    } else if hz < 500 {
        340
    } else if hz < 2_000 {
        -100
    } else if hz < 6_000 {
        120
    } else {
        220
    }
}

fn treble(hz: i32) -> i32 {
    if hz < 160 {
        -180
    } else if hz < 700 {
        -80
    } else if hz < 2_200 {
        60
    } else if hz < 7_000 {
        340
    } else {
        520
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_presets_and_advanced_settings_are_bounded() {
        assert_eq!(0, preset(-1));
        assert_eq!(13, preset(99));
        assert_eq!(0, stability(-1));
        assert_eq!(100, stability(200));
        assert_eq!(0, dialogue(-1));
        assert_eq!(100, dialogue(200));
        assert_eq!(0, boost(-1));
        assert_eq!(1_200, boost(9_999));
        assert_eq!(-1_200, preamp(-9_999));
        assert_eq!(0, preamp(99));
        assert_eq!(0, center_gain(-1));
        assert_eq!(1_200, center_gain(9_999));
        assert_eq!(-100, balance(-200));
        assert_eq!(100, balance(200));
    }

    #[test]
    fn channel_modes_are_bounded() {
        assert_eq!(CHANNEL_AUTO, channel_mode(-1));
        assert_eq!(CHANNEL_REVERSE, channel_mode(99));
        assert!(channel_is_auto(-1));
        assert!(!channel_is_auto(CHANNEL_STEREO));
        assert!(channel_can_balance(CHANNEL_AUTO));
        assert!(!channel_can_balance(CHANNEL_MONO));
    }

    #[test]
    fn channel_availability_requires_two_to_eight_channels() {
        assert!(!channel_count_available(1));
        assert!(channel_count_available(2));
        assert!(channel_count_available(8));
        assert!(!channel_count_available(9));
        assert!(!channel_available(CHANNEL_STEREO, 2));
        assert!(channel_available(CHANNEL_STEREO, 6));
        assert!(channel_available(CHANNEL_MONO, 2));
        assert!(channel_available(CHANNEL_REVERSE, 8));
        assert!(!channel_available(CHANNEL_AUTO, 1));
    }

    #[test]
    fn channel_resolution_and_clipping_follow_the_mode() {
        assert_eq!(CHANNEL_AUTO, channel_resolve(CHANNEL_STEREO, 2));
        assert_eq!(CHANNEL_STEREO, channel_resolve(CHANNEL_STEREO, 6));
        assert_eq!(CHANNEL_REVERSE, channel_resolve(CHANNEL_REVERSE, 8));
        assert!(!channel_can_clip(CHANNEL_AUTO, 8));
        assert!(!channel_can_clip(CHANNEL_MONO, 1));
        assert!(channel_can_clip(CHANNEL_MONO, 2));
        assert!(channel_can_clip(CHANNEL_STEREO, 6));
        assert!(channel_can_clip(CHANNEL_REVERSE, 8));
        assert!(!channel_can_clip(CHANNEL_REVERSE, 2));
    }

    #[test]
    fn preset_curves_match_the_hardcoded_music_modes() {
        let cases: &[(i32, &[(i32, i32)])] = &[
            (
                PRESET_NATURAL,
                &[(100, 80), (300, 40), (1_000, 0), (4_000, 80), (8_000, 60)],
            ),
            (
                PRESET_POP,
                &[
                    (100, 260),
                    (300, 100),
                    (1_000, 80),
                    (4_000, 280),
                    (8_000, 220),
                ],
            ),
            (
                PRESET_ROCK,
                &[
                    (100, 380),
                    (300, 140),
                    (1_000, 60),
                    (4_000, 340),
                    (8_000, 260),
                ],
            ),
            (
                PRESET_CLASSICAL,
                &[
                    (100, 40),
                    (400, 100),
                    (1_000, 140),
                    (4_000, 220),
                    (10_000, 100),
                ],
            ),
            (
                PRESET_CINEMA,
                &[
                    (100, 460),
                    (300, 220),
                    (1_000, -80),
                    (4_000, 180),
                    (8_000, 300),
                ],
            ),
            (
                PRESET_VOCAL,
                &[
                    (100, -180),
                    (300, -80),
                    (1_000, 140),
                    (4_000, 340),
                    (8_000, 100),
                ],
            ),
            (
                PRESET_BASS,
                &[
                    (100, 600),
                    (200, 460),
                    (500, 180),
                    (1_000, -120),
                    (4_000, -40),
                ],
            ),
            (
                PRESET_JAZZ,
                &[
                    (100, 140),
                    (300, 160),
                    (1_000, 120),
                    (4_000, 260),
                    (8_000, 140),
                ],
            ),
            (
                PRESET_DANCE,
                &[
                    (100, 560),
                    (200, 400),
                    (1_000, -160),
                    (4_000, 220),
                    (8_000, 400),
                ],
            ),
            (
                PRESET_ELECTRONIC,
                &[
                    (100, 440),
                    (300, 140),
                    (1_000, -120),
                    (4_000, 280),
                    (8_000, 520),
                ],
            ),
            (
                PRESET_HIPHOP,
                &[
                    (100, 600),
                    (300, 340),
                    (1_000, -100),
                    (4_000, 120),
                    (8_000, 220),
                ],
            ),
            (
                PRESET_TREBLE,
                &[
                    (100, -180),
                    (300, -80),
                    (1_000, 60),
                    (4_000, 340),
                    (8_000, 520),
                ],
            ),
            (PRESET_OFF, &[(100, 0), (1_000, 0), (8_000, 0)]),
            (PRESET_CUSTOM, &[(100, 0), (1_000, 0), (8_000, 0)]),
        ];
        for (preset, samples) in cases {
            for (hz, expected) in *samples {
                assert_eq!(*expected, preset_gain(*preset, *hz));
            }
        }
    }

    #[test]
    fn preset_levels_clamp_each_band_and_keep_java_integer_truncation() {
        let standard = [
            32_000, 64_000, 125_000, 250_000, 500_000, 1_000_000, 2_000_000, 4_000_000, 8_000_000,
            16_000_000,
        ];
        assert_eq!(
            vec![500, 500, 460, 460, 180, -120, -120, -40, -40, -40],
            preset_levels(PRESET_BASS, -200, 500, &standard)
        );
        assert_eq!(
            vec![80, 80, 80, 40, 0, 0, 80, 80, 60, 60],
            preset_levels(PRESET_NATURAL, -200, 200, &standard)
        );
        assert!(preset_levels(PRESET_NATURAL, -200, 200, &[]).is_empty());
    }

    #[test]
    fn effective_preamp_clamps_then_subtracts_the_largest_positive_band() {
        assert_eq!(-300, effective_preamp(0, &[100, 300, -50]));
        assert_eq!(-200, effective_preamp(-200, &[-100, -50]));
        assert_eq!(-1_200, effective_preamp(-9_999, &[]));
        assert_eq!(0, effective_preamp(999, &[]));
    }

    #[test]
    fn effective_balance_is_disabled_for_mono_and_clamped_otherwise() {
        assert_eq!(100, effective_balance(999, CHANNEL_AUTO));
        assert_eq!(-40, effective_balance(-40, CHANNEL_STEREO));
        assert_eq!(0, effective_balance(50, CHANNEL_MONO));
        assert_eq!(100, effective_balance(999, 99));
    }

    #[test]
    fn derived_audio_effect_values_share_one_policy_result() {
        assert_eq!(
            [100, -300, 1],
            effect_derived(999, CHANNEL_AUTO, 0, &[100, 300, -50])
        );
        assert_eq!(
            [0, -200, 0],
            effect_derived(50, CHANNEL_MONO, -200, &[-100, -50])
        );
    }
}
