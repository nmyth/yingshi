//! Start-up crash-loop guard: the persisted state machine.
//!
//! A configuration load arms the guard. A process that ends while armed counts once; two in a
//! row pause automatic loads. A load the user asks for while paused is one try, so ending the
//! same way pauses again at the next launch. The Android side owns the state file, the 15-second
//! stability timer and `ApplicationExitInfo`.

pub const LIMIT: i32 = 2;
pub const MAX_DEATHS: i32 = 99;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State {
    pub deaths: i32,
    pub armed: bool,
    pub retried: bool,
}

impl State {
    pub fn parse(text: Option<&str>) -> Self {
        let text = text.unwrap_or("").trim();
        let parts: Vec<&str> = if text.is_empty() {
            Vec::new()
        } else {
            text.split(' ').collect()
        };
        if parts.len() != 2 && !(parts.len() == 3 && parts[2] == "1") {
            return Self::default();
        }
        let Ok(deaths) = parts[0].parse::<i32>() else {
            return Self::default();
        };
        Self {
            deaths: deaths.clamp(0, MAX_DEATHS),
            armed: parts[1] == "1",
            retried: parts.len() == 3,
        }
    }

    pub fn encode(&self) -> String {
        format!(
            "{} {}{}",
            self.deaths,
            if self.armed { "1" } else { "0" },
            if self.retried { " 1" } else { "" }
        )
    }

    /// A new process: the one before it ended while armed, or it did not.
    pub fn started(&mut self, on_purpose: bool) {
        if self.armed && !on_purpose {
            self.deaths += 1;
        }
        self.armed = false;
    }

    pub fn paused(&self) -> bool {
        self.deaths >= LIMIT
    }

    /// Paused again straight after a load the user asked for.
    pub fn retry_failed(&self) -> bool {
        self.retried && self.paused()
    }

    pub fn loading(&mut self, automatic: bool) {
        if !automatic {
            // Asked for while paused: one death short of the limit, so ending the same way
            // pauses at once.
            self.retried = self.paused();
            self.deaths = if self.retried { LIMIT - 1 } else { 0 };
        }
        self.armed = true;
    }

    pub fn disarm(&mut self) {
        self.armed = false;
        self.retried = false;
    }

    pub fn stable(&mut self) {
        self.deaths = 0;
        self.armed = false;
        self.retried = false;
    }
}

/// `ApplicationExitInfo` reasons that are somebody's decision, recorded after the guard was armed.
pub fn on_purpose(reason: i32, exit_at: i64, armed_at: i64) -> bool {
    let asked = matches!(reason, 8 | 10 | 11 | 15 | 16);
    asked && armed_at > 0 && exit_at >= armed_at - 1_000
}

#[cfg(test)]
mod tests {
    use super::*;

    fn next(last: &State) -> State {
        let mut state = State::parse(Some(&last.encode()));
        state.started(false);
        state
    }

    #[test]
    fn two_launches_that_die_while_loading_pause_the_third() {
        let mut state = next(&State::default());
        assert!(!state.paused());
        state.loading(true);
        state = next(&state);
        assert_eq!(state.deaths, 1);
        assert!(!state.paused());
        state.loading(true);
        state = next(&state);
        assert!(state.paused());
        state = next(&state);
        assert!(state.paused());
        assert_eq!(state.deaths, 2);
    }

    #[test]
    fn an_ending_asked_for_is_not_a_crash() {
        let mut state = State::default();
        state.loading(true);
        state = State::parse(Some(&state.encode()));
        state.started(true);
        assert_eq!(state.deaths, 0);
        assert!(!state.armed);
        state.loading(true);
        state = State::parse(Some(&state.encode()));
        state.started(true);
        assert!(!state.paused());
        state.loading(true);
        state = next(&state);
        assert_eq!(state.deaths, 1);
    }

    #[test]
    fn only_a_decision_recorded_after_the_guard_was_armed_is_on_purpose() {
        let armed = 1_000_000;
        for reason in [8, 10, 11, 15, 16] {
            assert!(on_purpose(reason, armed + 4_000, armed));
        }
        assert!(on_purpose(10, armed - 500, armed));
        for reason in [0, 1, 2, 3, 4, 5, 6, 7, 9, 12, 13, 14, 17] {
            assert!(!on_purpose(reason, armed + 4_000, armed));
        }
        assert!(!on_purpose(10, armed - 60_000, armed));
        assert!(!on_purpose(10, armed + 4_000, 0));
    }

    #[test]
    fn a_load_asked_for_while_paused_is_one_try() {
        let mut state = State::parse(Some("2 0"));
        assert!(state.paused());
        assert!(!state.retry_failed());
        state.loading(false);
        assert!(!state.paused());
        state = next(&state);
        assert!(state.paused());
        assert!(state.retry_failed());
        state = next(&state);
        assert!(state.retry_failed());
        state.loading(false);
        assert!(!state.paused());
        assert!(next(&state).retry_failed());
    }

    #[test]
    fn a_try_that_survives_clears_everything() {
        let mut state = State::parse(Some("2 0"));
        state.loading(false);
        state.stable();
        assert_eq!(state.encode(), "0 0");
        assert!(!next(&state).paused());
    }

    #[test]
    fn a_try_that_only_failed_to_load_is_not_held_as_a_retry() {
        let mut state = State::parse(Some("2 0"));
        state.loading(false);
        state.disarm();
        state = next(&state);
        assert!(!state.paused());
        state.loading(true);
        state = next(&state);
        assert!(state.paused());
        assert!(!state.retry_failed());
    }

    #[test]
    fn a_load_asked_for_when_not_paused_starts_the_count_again() {
        let mut state = State::parse(Some("1 0"));
        state.loading(false);
        state = next(&state);
        assert_eq!(state.deaths, 1);
        assert!(!state.paused());
        state.loading(true);
        state = next(&state);
        assert!(state.paused());
        assert!(!state.retry_failed());
    }

    #[test]
    fn surviving_failing_or_leaving_is_not_a_crash() {
        let mut state = State::parse(Some("1 0"));
        state.loading(true);
        state.stable();
        assert_eq!(state.encode(), "0 0");
        state = State::parse(Some("1 0"));
        state.loading(true);
        state.disarm();
        assert_eq!(next(&state).deaths, 1);
        state = State::default();
        state.loading(true);
        state.stable();
        assert_eq!(next(&state).deaths, 0);
    }

    #[test]
    fn a_damaged_file_starts_clean() {
        for text in [
            None,
            Some(""),
            Some("x"),
            Some("1"),
            Some("a b"),
            Some("3 1 9"),
            Some("1 1 0"),
            Some("1 1 1 1"),
        ] {
            assert_eq!(State::parse(text).encode(), "0 0");
        }
        assert_eq!(State::parse(Some("1 1 1")).encode(), "1 1 1");
        assert_eq!(State::parse(Some("5000 1")).encode(), "99 1");
        assert_eq!(State::parse(Some("-4 0")).encode(), "0 0");
    }
}
