Looking at this task, I need to implement a token-bucket rate limiter with continuous token growth, fractional token tracking, and a user-provided clock.

**Key design decisions:**
- Use milli-tokens (`u128`) to keep exact fractional arithmetic (growth is `t * per_second` milli-tokens per `t` ms — always integer, no rounding drift).
- Store `(tokens_milli, last_time_ms)` per key.
- Handle clock going back via `saturating_sub`.
- `RetryAfter` uses integer ceiling division.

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

pub struct Limiter<C, K = String> {
    clock: C,
    capacity: u64,
    capacity_milli: u128,
    per_second: u128,
    buckets: HashMap<K, (u128, u64)>,
}

impl<C, K> Limiter<C, K>
where
    C: Clock,
    K: Eq + Hash,
{
    pub fn new(clock: C, capacity: u64, per_second: u64) -> Self {
        assert!(capacity >= 1, "capacity must be at least 1");
        assert!(per_second >= 1, "per_second must be at least 1");
        Limiter {
            clock,
            capacity,
            capacity_milli: capacity as u128 * 1000,
            per_second: per_second as u128,
            buckets: HashMap::new(),
        }
    }

    /// Number of whole tokens currently in the bucket.
    /// Does not create the bucket; an unseen key is considered full.
    pub fn tokens(&self, key: &K) -> u64 {
        match self.buckets.get(key) {
            Some((stored, last)) => {
                let now = self.clock.now_ms();
                let elapsed = now.saturating_sub(*last);
                let current = (*stored + elapsed as u128 * self.per_second).min(self.capacity_milli);
                (current / 1000) as u64
            }
            None => self.capacity,
        }
    }

    /// Try to acquire `n` tokens from the bucket for `key`.
    pub fn try_acquire(&mut self, key: K, n: u64) -> Result<(), Denied> {
        if n > self.capacity {
            return Err(Denied::TooMany);
        }

        let now = self.clock.now_ms();
        let capacity_milli = self.capacity_milli;
        let per_second = self.per_second;

        // A new bucket starts full.
        let entry = self.buckets.entry(key).or_insert_with(|| (capacity_milli, now));

        let stored = entry.0;
        let last = entry.1;
        let elapsed = now.saturating_sub(last);
        let current = (stored + elapsed as u128 * per_second).min(capacity_milli);

        let need = n as u128 * 1000;
        if current >= need {
            entry.0 = current - need;
            entry.1 = now;
            Ok(())
        } else {
            // Smallest whole ms after which the bucket will have `n` tokens.
            // Need current + ms * per_second >= need  =>  ms >= (need - current) / per_second
            let diff = need - current;
            let ms = (diff + per_second - 1) / per_second;
            Err(Denied::RetryAfter(ms as u64))
        }
    }

    /// Number of keys seen so far.
    pub fn buckets(&self) -> usize {
        self.buckets.len()
    }

    /// Drop buckets that are full now, so their keys count as new again.
    pub fn forget_full(&mut self) {
        let now = self.clock.now_ms();
        self.buckets.retain(|_, (stored, last)| {
            let elapsed = now.saturating_sub(*last);
            let current = (*stored + elapsed as u128 * self.per_second).min(self.capacity_milli);
            current != self.capacity_milli
        });
    }
}
```