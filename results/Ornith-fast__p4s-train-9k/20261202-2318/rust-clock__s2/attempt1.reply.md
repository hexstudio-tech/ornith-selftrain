# Clock Implementation

I'll store the time internally as minutes since midnight, which makes arithmetic and normalization straightforward. I'll derive `PartialEq` and `Eq` so clocks with the same time compare equal, and implement `Display` for `.to_string()`.

src/lib.rs
```rust
use std::fmt;

/// Number of minutes in a day, used for normalizing time.
const MINUTES_PER_DAY: i32 = 24 * 60;

/// A clock that represents a time of day (without a date).
///
/// Time is stored internally as the number of minutes since midnight,
/// normalized to the range `[0, MINUTES_PER_DAY)`. This makes
/// arithmetic and equality comparisons simple.
#[derive(Debug, PartialEq, Eq)]
pub struct Clock {
    minutes_since_midnight: i32,
}

impl Clock {
    /// Construct a new `Clock` from the given hours and minutes.
    ///
    /// The result is normalized so that it always represents a valid time
    /// within a single day, correctly handling overflow and negative values.
    pub fn new(hours: i32, minutes: i32) -> Self {
        let total_minutes = hours * 60 + minutes;
        // Bring the value into the range [0, MINUTES_PER_DAY).
        // The double modulo handles both positive overflow and negative values.
        let normalized = ((total_minutes % MINUTES_PER_DAY) + MINUTES_PER_DAY) % MINUTES_PER_DAY;
        Clock {
            minutes_since_midnight: normalized,
        }
    }

    /// Add (or subtract, if negative) the given number of minutes to this clock.
    pub fn add_minutes(&self, minutes: i32) -> Self {
        Clock::new(0, self.minutes_since_midnight + minutes)
    }
}

/// Display the clock as a zero-padded `HH:MM` string.
impl fmt::Display for Clock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:02}:{:02}",
            self.minutes_since_midnight / 60,
            self.minutes_since_midnight % 60
        )
    }
}
```