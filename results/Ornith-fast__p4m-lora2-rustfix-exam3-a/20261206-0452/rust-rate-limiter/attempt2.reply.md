I need to fix two issues:
1. Add `Clone` bound to `K` so `key.clone()` returns `K` (not `&K`).
2. Convert `n` to `u128` for the comparison with `self.capacity`.

src/lib.rs
```rust
use std::collections::HashMap;
use std::hash::Hash;

pub trait Clock {
    fn now_ms(&self) -> u64;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Denied {
    TooMany,
    RetryAfter(u64),
}

#[derive(Clone)]
struct Bucket {
    // Current token count multiplied by 1000 (fixed point), capped at capacity * 1000.
    raw: u128,
    // Timestamp (ms) at which `raw` was last updated.
    last_ms: u64,
}

pub struct Limiter<C, K> {
    clock: C,
    capacity: u128,
    per_second: u128,
    buckets: HashMap<K, Bucket>,
}

impl<C: Clock, K: Eq + Hash + Clone> Limiter<C, K> {
    pub fn new(clock: C, capacity: u64, per_second: u64) -> Self {
        assert!(capacity >= 1, "capacity must be at least 1");
        assert!(per_second >= 1, "per_second must be at least 1");
        Self {
            clock,
            capacity: capacity as u128,
            per_second: per_second as u128,
            buckets: HashMap::new(),
        }
    }

    fn max_raw(&self) -> u128 {
        self.capacity * 1000
    }

    /// Refill a bucket based on elapsed time. Creates the bucket if absent
    /// (starting full), as required for acquire operations.
    fn refill(&mut self, key: &K) {
        let now = self.clock.now_ms();
        let entry = self
            .buckets
            .entry(key.clone())
            .or_insert_with(|| Bucket {
                raw: self.max_raw(),
                last_ms: now,
            });
        if now > entry.last_ms {
            let t = (now - entry.last_ms) as u128;
            let gain = t.saturating_mul(self.per_second);
            entry.raw = (entry.raw.saturating_add(gain)).min(self.max_raw());
            entry.last_ms = now;
        }
    }

    /// Number of whole tokens the bucket has now. Does not create the bucket.
    pub fn tokens(&self, key: &K) -> u64 {
        let now = self.clock.now_ms();
        match self.buckets.get(key) {
            None => self.capacity as u64,
            Some(b) => {
                let current = if now > b.last_ms {
                    let t = (now - b.last_ms) as u128;
                    let gain = t.saturating_mul(self.per_second);
                    (b.raw.saturating_add(gain)).min(self.max_raw())
                } else {
                    b.raw
                };
                (current / 1000) as u64
            }
        }
    }

    pub fn try_acquire(&mut self, key: &K, n: u64) -> Result<(), Denied> {
        if n as u128 > self.capacity {
            return Err(Denied::TooMany);
        }
        self.refill(key);
        let entry = self
            .buckets
            .get_mut(key)
            .expect("refill guarantees the bucket exists");
        let needed_tokens = n as u128 * 1000;
        if entry.raw >= needed_tokens {
            entry.raw -= needed_tokens;
            Ok(())
        } else {
            let deficit = needed_tokens - entry.raw;
            // Smallest ms such that deficit + ms * per_second >= 1000, i.e.
            // ms >= deficit / per_second, rounded up.
            let ms = (deficit + self.per_second - 1) / self.per_second;
            Err(Denied::RetryAfter(ms as u64))
        }
    }

    pub fn buckets(&self) -> usize {
        self.buckets.len()
    }

    pub fn forget_full(&mut self) {
        let full = self.max_raw();
        self.buckets.retain(|_, b| b.raw != full);
    }
}
```