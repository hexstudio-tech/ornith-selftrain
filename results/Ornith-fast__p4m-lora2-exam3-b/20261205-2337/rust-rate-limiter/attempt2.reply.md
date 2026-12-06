Two issues to fix:
1. Unnecessary parentheses warning in `tokens`.
2. `ms` is `u128` but `RetryAfter` needs `u64` — cast it (the value fits since it's at most `capacity * 1000`).

src/lib.rs
```rust
use std::collections::HashMap;
use std::hash::Hash;

pub trait Clock {
    fn now_ms(&self) -> u64;
}

pub enum Denied {
    TooMany,
    RetryAfter(u64),
}

/// A bucket stores its token count in *millitokens* (1/1000 of a token) so that
/// fractional growth is tracked exactly using integer arithmetic.
struct Bucket {
    /// current tokens, scaled by 1000
    tokens: u128,
    /// timestamp (ms) at which `tokens` was last updated
    last_ms: u64,
}

impl Bucket {
    fn refill(&mut self, now_ms: u64, capacity_millis: u128, per_second: u128) {
        if now_ms >= self.last_ms {
            let t = (now_ms - self.last_ms) as u128;
            let gained = t * per_second;
            self.tokens = (self.tokens + gained).min(capacity_millis);
            self.last_ms = now_ms;
        }
        // if the clock went backwards, no time has passed -> do nothing
    }
}

pub struct Limiter<C, K> {
    clock: C,
    buckets: HashMap<K, Bucket>,
    capacity: u64,
    per_second: u64,
}

impl<C: Clock, K: Hash + Eq> Limiter<C, K> {
    pub fn new(clock: C, capacity: u64, per_second: u64) -> Self {
        assert!(capacity >= 1, "capacity must be at least 1");
        assert!(per_second >= 1, "per_second must be at least 1");
        Self {
            clock,
            buckets: HashMap::new(),
            capacity,
            per_second,
        }
    }

    pub fn try_acquire(&mut self, key: K, n: u64) -> Result<(), Denied> {
        if n > self.capacity {
            return Err(Denied::TooMany);
        }

        let now = self.clock.now_ms();
        let capacity_millis = self.capacity as u128 * 1000;
        let per_second_u128 = self.per_second as u128;

        let bucket = self
            .buckets
            .entry(key)
            .or_insert_with(|| Bucket {
                tokens: capacity_millis, // new bucket starts full
                last_ms: now,
            });
        bucket.refill(now, capacity_millis, per_second_u128);

        let need = n as u128 * 1000;
        if bucket.tokens >= need {
            bucket.tokens -= need;
            Ok(())
        } else {
            let missing = need - bucket.tokens;
            // smallest whole ms so that `missing` millitokens are added
            let ms = ((missing + per_second_u128 - 1) / per_second_u128) as u64;
            Err(Denied::RetryAfter(ms))
        }
    }

    pub fn tokens(&self, key: &K) -> u64 {
        match self.buckets.get(key) {
            None => self.capacity,
            Some(bucket) => {
                let now = self.clock.now_ms();
                let capacity_millis = self.capacity as u128 * 1000;
                let per_second_u128 = self.per_second as u128;
                let tokens = if now >= bucket.last_ms {
                    let t = (now - bucket.last_ms) as u128;
                    (bucket.tokens + t * per_second_u128).min(capacity_millis)
                } else {
                    bucket.tokens
                };
                (tokens / 1000) as u64
            }
        }
    }

    pub fn buckets(&self) -> usize {
        self.buckets.len()
    }

    pub fn forget_full(&mut self) {
        let now = self.clock.now_ms();
        let capacity_millis = self.capacity as u128 * 1000;
        let per_second_u128 = self.per_second as u128;
        self.buckets.retain(|_, bucket| {
            bucket.refill(now, capacity_millis, per_second_u128);
            bucket.tokens < capacity_millis
        });
    }
}
```