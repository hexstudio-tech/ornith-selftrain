use std::fmt;

/// A clock that tracks time within a 24-hour day, storing the time
/// as the number of minutes since midnight (0..=1439).
#[derive(Debug, PartialEq, Eq)]
pub struct Clock {
    minutes: i32,
}

impl Clock {
    pub fn new(hours: i32, minutes: i32) -> Self {
        // Total minutes relative to midnight, then wrap into a single day.
        // The double-modulo handles negative inputs correctly.
        let total = hours * 60 + minutes;
        let normalized = ((total % 1440) + 1440) % 1440;
        Clock { minutes: normalized }
    }

    pub fn add_minutes(&self, minutes: i32) -> Self {
        Clock::new(0, self.minutes + minutes)
    }
}

impl fmt::Display for Clock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}:{:02}", self.minutes / 60, self.minutes % 60)
    }
}
