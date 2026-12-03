# Reasoning

I'll store the clock time internally as **minutes since midnight**, normalized into the range `[0, 1440)` using `rem_euclid`, which correctly handles negative inputs (e.g., `-1` hour wraps to `23:00`, and subtracting minutes past midnight wraps around).

Key design decisions:
- `rem_euclid(1440)` normalizes any total minutes (positive or negative) into a valid clock time in one step.
- `add_minutes` reuses `new` by treating the current stored minutes as the offset from midnight.
- Derive `PartialEq`/`Eq` (and `Debug`/`Clone`) so equality works by value.
- Implement `Display` for the `HH:MM` string format.

```
src/lib.rs
```
```rust
use std::fmt;

const MINUTES_PER_DAY: i32 = 24 * 60;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clock {
    /// Minutes since midnight, always normalized to the range [0, MINUTES_PER_DAY).
    minutes: i32,
}

impl Clock {
    pub fn new(hours: i32, minutes: i32) -> Self {
        let total = hours * 60 + minutes;
        // rem_euclid correctly handles negative totals, wrapping them into [0, 1440).
        Clock {
            minutes: total.rem_euclid(MINUTES_PER_DAY),
        }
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
```

```
Cargo.toml
```
```toml
[package]
name = "clock"
version = "0.1.0"
edition = "2024"

# Not all libraries from crates.io are available in Exercism's test runner.
# The full list of available libraries is here:
# https://github.com/exercism/rust-test-runner/blob/main/local-registry/Cargo.toml
[dependencies]
```