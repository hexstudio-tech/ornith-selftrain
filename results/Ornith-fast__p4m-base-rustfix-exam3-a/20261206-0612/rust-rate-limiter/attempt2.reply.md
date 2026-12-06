The tests pass keys as both `&str` (`"b"`) and `String` (`"a".to_string()`). My generic `K` defaulting to `String` rejected the `&str` cases. I'll drop the generic and make the public methods accept `impl Into<String>`, so both `&str` and `String` work, while storing `String` keys internally.

src/lib.rs
```rust
use std::collections::HashMap;

pub trait Clock {
    fn now_ms(&self) -> u64;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Denied {
    TooMany,
    RetryAfter(u64),
}

pub struct Limiter<C> {
    clock: C,
    capacity: u64,
    capacity_milli: u128,
    per_second: u128,
    buckets: HashMap<String, (u128, u64)>,
}

impl<C> Limiter<C>
where
    C: Clock,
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
    pub fn tokens(&self, key: impl Into<String>) -> u64 {
        let k = key.into();
        match self.buckets.get(&k) {
            Some((stored, last)) => {
                let now = self.clock.now_ms();
                let elapsed = now.saturating_sub(*last);
                let current = (*stored
                    + elapsed.saturating_mul(self.per_second))
                    .min(self.capacity_milli);
                (current / 1000) as u64
            }
            None => self.capacity,
        }
    }

    /// Try to acquire `n` tokens from the bucket for `key`.
    pub fn try_acquire(&mut self, key: impl Into<String>, n: u64) -> Result<(), Denied> {
        if n > self.capacity {
            return Err(Denied::TooMany);
        }

        let now = self.clock.now_ms();
        let capacity_milli = self.capacity_milli;
        let per_second = self.per_second;

        // A new bucket starts full.
        let entry = self.buckets.entry(key.into()).or_insert_with(|| (capacity_milli, now));

        let stored = entry.0;
        let last = entry.1;
        let elapsed = now.saturating_sub(last);
        let current = (stored + elapsed.saturating_mul(per_second)).min(capacity_milli);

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
            let current = (*stored + elapsed.saturating_mul(self.per_second)).min(self.capacity_milli);
            current != self.capacity_milli
        });
    }
}
```