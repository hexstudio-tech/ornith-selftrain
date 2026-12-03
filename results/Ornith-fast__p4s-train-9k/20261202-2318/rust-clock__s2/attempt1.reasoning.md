Let me implement a Clock that handles times without dates. I need to:

1. Add and subtract minutes
2. Two clocks representing the same time should be equal
3. Implement `.to_string()` via Display trait

Let me think about the design. I'll store the time as minutes since midnight (or hours and minutes). Using minutes since midnight makes arithmetic easier.

Let me implement:

```rust
use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub struct Clock {
    minutes_since_midnight: i32,
}

impl Clock {
    pub fn new(hours: i32, minutes: i32) -> Self {
        let total_minutes = hours * 60 + minutes;
        // Normalize to [0, 1440)
        let normalized = ((total_minutes % 1440) + 1440) % 1440;
        Clock {
            minutes_since_midnight: normalized,
        }
    }

    pub fn add_minutes(&self, minutes: i32) -> Self {
        Clock::new(0, self.minutes_since_midnight + minutes)
    }
}

impl fmt::Display for Clock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}:{:02}", self.minutes_since_midnight / 60, self.minutes_since_midnight % 60)
    }
}
```

Wait, I need to double-check the normalization. `hours * 60 + minutes` could be negative. For example, hours = -1, minutes = -40. total_minutes = -100. 

`-100 % 1440` in Rust = -100 (Rust's `%` returns a result with the sign of the dividend). Then `-100 + 1440 = 1340`. Then `1340 % 1440 = 1340`. So normalized = 1340. That's 22:20. Let me verify: -1 hour -40 minutes = -100 minutes from midnight. -100 minutes = -1:40. Adding 24 hours = 22:20. Yes, correct.

Let me use the helper approach in `add_minutes` to reuse normalization logic. Actually, I'll just compute directly.

Let me refine. I'll create a private helper.

Actually, let me keep it simple and use `Clock::new` in `add_minutes`.

Let me write the final version.

For `add_minutes`, I want to add minutes to the current time. `self.minutes_since_midnight + minutes` then normalize. I can call `Clock::new(0, self.minutes_since_midnight + minutes)`.

Let me finalize.