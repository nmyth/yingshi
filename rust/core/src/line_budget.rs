//! Per-window log line budget. A burst of one event kind may write only its first lines.

pub struct Budget {
    lines: i32,
    window_ms: i64,
    window_start: i64,
    used: i32,
}

impl Budget {
    pub fn new(lines: i32, window_ms: i64) -> Self {
        Self {
            lines,
            window_ms,
            window_start: i64::MIN,
            used: 0,
        }
    }

    pub fn from_parts(lines: i32, window_ms: i64, window_start: i64, used: i32) -> Self {
        Self {
            lines,
            window_ms,
            window_start,
            used,
        }
    }

    pub fn window_start(&self) -> i64 {
        self.window_start
    }

    pub fn used(&self) -> i32 {
        self.used
    }

    /// A clock set back opens a new window rather than silencing the log.
    pub fn take(&mut self, now: i64) -> bool {
        if self.window_start == i64::MIN
            || now.wrapping_sub(self.window_start) >= self.window_ms
            || now < self.window_start
        {
            self.window_start = now;
            self.used = 0;
        }
        let allowed = self.used < self.lines;
        self.used = self.used.wrapping_add(1);
        allowed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_first_lines_of_each_window_are_written() {
        let mut budget = Budget::new(20, 60_000);
        let mut written = 0;
        for i in 0..700 {
            if budget.take(1_000 + i * 5) {
                written += 1;
            }
        }
        assert_eq!(written, 20);
        assert!(!budget.take(60_999));
        assert!(budget.take(61_000));
        for _ in 0..30 {
            budget.take(61_000);
        }
        assert!(budget.take(5));
    }

    #[test]
    fn a_zero_line_budget_never_allows_a_line() {
        let mut budget = Budget::new(0, 60_000);
        assert!(!budget.take(1_000));
        assert_eq!(budget.used(), 1);
    }

    #[test]
    fn a_zero_window_opens_every_time() {
        let mut budget = Budget::new(1, 0);
        assert!(budget.take(1_000));
        assert!(budget.take(1_000));
    }

    #[test]
    fn a_huge_clock_jump_does_not_overflow() {
        let mut budget = Budget::from_parts(1, i64::MAX, i64::MAX - 10, 0);
        assert!(budget.take(i64::MIN));
    }
}
