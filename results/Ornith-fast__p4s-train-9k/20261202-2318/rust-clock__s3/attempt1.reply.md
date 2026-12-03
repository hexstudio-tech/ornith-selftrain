# Solution

The key insight is to store the time internally as total minutes since midnight, normalized into the range `[0, 1440)` using `rem_euclid` (which correctly handles negative values). This makes equality trivial (derive `PartialEq`) and formatting straightforward.

Implementing the `Display` trait automatically provides `.to_string()` via the `ToString` trait.

src/lib.rs
```rust
use std::fmt;

const MINUTES_PER_HOUR: i32 = 60;
const MINUTES_PER_DAY: i32 = 24 * MINUTES_PER_HOUR;

#[derive(Debug, PartialEq, Eq, Hash)]
pub struct Clock {
    /// Total minutes since midnight, normalized to the range [0, 1440).
    minutes: i32,
}

impl Clock {
    pub fn new(hours: i32, minutes: i32) -> Self {
        let total_minutes = hours * MINUTES_PER_HOUR + minutes;
        Clock {
            minutes: total_minutes.rem_euclid(MINUTES_PER_DAY),
        }
    }

    pub fn add_minutes(&self, minutes: i32) -> Self {
        Clock::new(0, self.minutes + minutes)
    }
}

impl fmt::Display for Clock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:02}:{:02}",
            self.minutes / MINUTES_PER_HOUR,
            self.minutes % MINUTES_PER_HOUR
        )
    }
}
```

**How it works:**

- **`new`** converts everything to minutes, then uses `rem_euclid(1440)` to roll over across day boundaries and correctly handle negative inputs (e.g. `-1` hours → `23:00`, `-1:-15` → `22:45`).
- **`add_minutes`** reuses `new` by treating the current total minutes as the minute offset from midnight, so subtraction (`minutes < 0`) and overflow are handled uniformly.
- **`Display`** formats as `HH:MM` with zero-padding; this gives us `.to_string()` for free.
- **`PartialEq`** is derived, so two clocks at the same normalized time compare equal.