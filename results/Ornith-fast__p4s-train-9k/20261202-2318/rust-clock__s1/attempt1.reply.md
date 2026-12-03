# Clock Implementation

I'll implement the `Clock` struct storing time as minutes since midnight, which simplifies normalization, comparison, and arithmetic.

Key design decisions:
- **Store as minutes**: Normalizing and comparing is trivial when everything is `i32` minutes since midnight (0–1439).
- **Normalization**: Rust's `%` keeps the sign of the dividend, so I use `((x % 1440) + 1440) % 1440` to correctly wrap negative times.
- **Equality**: Deriving `PartialEq`/`Eq` makes two clocks with the same normalized time equal.
- **Display**: Implementing `Display` gives `.to_string()` for free.

src/lib.rs
```rust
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
```

Cargo.toml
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

**How it works:**
- `Clock::new(25, 0)` → `total = 1500` → `1500 % 1440 = 60` → `01:00`
- `Clock::new(-1, 0)` → `total = -60` → `(-60 % 1440 + 1440) % 1440 = 1380` → `23:00`
- `add_minutes` delegates to `new`, so subtracting minutes (passing a negative) and crossing midnight all work through the same normalization logic.
- Since normalized values are identical, `#[derive(PartialEq, Eq)]` gives correct equality for free.