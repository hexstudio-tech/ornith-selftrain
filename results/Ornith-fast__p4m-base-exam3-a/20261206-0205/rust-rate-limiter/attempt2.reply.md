The errors reveal two issues:
1. `Denied` needs `Debug` (for `assert_eq!`).
2. `E0107` — the test uses `Limiter<C>` with **one** type parameter, but my struct has two (`C`, `K`). The template `pub struct Limiter<C>` confirms the single-parameter design, so I'll fix the key type to a concrete `String` internally while accepting `&str` in the API (matching `try_acquire("k", 2)`).

src/lib.rs
```rust
use std::collections::HashMap;

pub trait Clock {
    fn now_ms(&self) -> u64;
}

#[derive(Debug)]
pub enum Denied {
    TooMany,
    RetryAfter(u64),
}

/// A single bucket. Tokens are tracked in units of 1/1000 of a token
/// (`tokens_milli`) so fractional growth is represented exactly.
struct Bucket {
    tokens_milli: u64,
    last_update: u64,
}

impl Bucket {
    /// Tokens available at time `now` (without mutating state).
    fn tokens_at(&self, now: u64, per_second: u64, max_milli: u64) -> u64 {
        if now > self.last_update {
            let t = now - self.last_update;
            let gain = t.saturating_mul(per_second);
            self.tokens_milli.saturating_add(gain).min(max_milli)
        } else {
            // Clock went backwards (or is unchanged): no time has passed.
            self.tokens_milli
        }
    }

    /// Advance the bucket to time `now`, updating stored state.
    fn advance(&mut self, now: u64, per_second: u64, max_milli: u64) {
        let t = now.saturating_sub(self.last_update);
        let gain = t.saturating_mul(per_second);
        self.tokens_milli = self.tokens_milli.saturating_add(gain).min(max_milli);
        self.last_update = now;
    }
}

pub struct Limiter<C> {
    clock: C,
    capacity: u64,
    per_second: u64,
    buckets: HashMap<String, Bucket>,
}

impl<C: Clock> Limiter<C> {
    pub fn new(clock: C, capacity: u64, per_second: u64) -> Self {
        assert!(capacity >= 1, "capacity must be at least 1");
        assert!(per_second >= 1, "per_second must be at least 1");
        Limiter {
            clock,
            capacity,
            per_second,
            buckets: HashMap::new(),
        }
    }

    /// Number of whole tokens the bucket currently has.
    /// Does not create the bucket; a never-seen key reports `capacity`.
    pub fn tokens(&self, key: &str) -> u64 {
        match self.buckets.get(key) {
            Some(bucket) => {
                let now = self.clock.now_ms();
                bucket
                    .tokens_at(now, self.per_second, self.max_milli())
                    / 1000
            }
            None => self.capacity,
        }
    }

    /// Try to acquire `n` tokens from the bucket for `key`.
    pub fn try_acquire(&mut self, key: &str, n: u64) -> Result<(), Denied> {
        if n > self.capacity {
            return Err(Denied::TooMany);
        }

        let now = self.clock.now_ms();
        let max_milli = self.max_milli();

        let entry = self
            .buckets
            .entry(key.to_string())
            .or_insert_with(|| Bucket {
                // A bucket for a new key starts full.
                tokens_milli: max_milli,
                last_update: now,
            });

        entry.advance(now, self.per_second, max_milli);

        let n_milli = n.saturating_mul(1000);
        if entry.tokens_milli >= n_milli {
            entry.tokens_milli -= n_milli;
            Ok(())
        } else {
            let deficit = n_milli - entry.tokens_milli;
            let ms = deficit.div_ceil(self.per_second);
            Err(Denied::RetryAfter(ms))
        }
    }

    /// Number of keys seen so far.
    pub fn buckets(&self) -> usize {
        self.buckets.len()
    }

    /// Drop buckets that are full now, so their keys count as new again.
    pub fn forget_full(&mut self) {
        let now = self.clock.now_ms();
        let max_milli = self.max_milli();
        self.buckets.retain(|_, bucket| {
            bucket.advance(now, self.per_second, max_milli);
            bucket.tokens_milli < max_milli
        });
    }

    fn max_milli(&self) -> u64 {
        self.capacity.saturating_mul(1000)
    }
}
```