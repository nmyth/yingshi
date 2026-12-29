//! Memory-pressure signals: which trim levels matter and how often a level may be logged.

pub const REPEAT_MS: i64 = 30_000;

/// `ComponentCallbacks2.TRIM_MEMORY_UI_HIDDEN` means the UI was hidden, not memory pressure.
pub fn trim_relevant(level: i32) -> bool {
    level != 20
}

#[derive(Default)]
pub struct Repeat {
    last_level: String,
    last_logged: i64,
}

impl Repeat {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_state(last_level: String, last_logged: i64) -> Self {
        Self {
            last_level,
            last_logged,
        }
    }

    /// A new level is logged at once; the same level again only after 30 s.
    pub fn should_log(&mut self, level: &str, now: i64) -> bool {
        if level == self.last_level && now.wrapping_sub(self.last_logged) < REPEAT_MS {
            return false;
        }
        self.last_level = level.to_string();
        self.last_logged = now;
        true
    }

    pub fn last_level(&self) -> &str {
        &self.last_level
    }

    pub fn last_logged(&self) -> i64 {
        self.last_logged
    }
}

pub fn detail(
    level: &str,
    avail_mb: i64,
    threshold_mb: i64,
    low: bool,
    java_mb: i64,
    native_mb: i64,
) -> String {
    format!(
        "level={level} avail={avail_mb}MB threshold={threshold_mb}MB low={low} java={java_mb}MB native={native_mb}MB"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_level_is_logged_at_once_the_same_one_every_thirty_seconds() {
        let mut repeat = Repeat::new();
        assert!(repeat.should_log("5", 1_000));
        assert!(!repeat.should_log("5", 20_000));
        assert!(repeat.should_log("15", 20_500));
        assert!(repeat.should_log("5", 21_000));
        assert!(!repeat.should_log("5", 50_999));
        assert!(repeat.should_log("5", 51_000));
    }

    #[test]
    fn hiding_the_ui_is_not_memory_pressure() {
        assert!(!trim_relevant(20));
        for level in [5, 10, 15, 40, 60, 80] {
            assert!(trim_relevant(level), "{level}");
        }
    }

    #[test]
    fn the_log_line_keeps_every_measurement() {
        assert_eq!(
            detail("15", 128, 64, true, 96, 32),
            "level=15 avail=128MB threshold=64MB low=true java=96MB native=32MB"
        );
    }

    #[test]
    fn a_null_measurement_keeps_the_java_minus_one() {
        assert_eq!(
            detail("low", -1, -1, false, 10, 20),
            "level=low avail=-1MB threshold=-1MB low=false java=10MB native=20MB"
        );
    }
}
