Looking at this problem, I need to implement a token-bucket rate limiter with continuous token growth.

**Key design decisions:**
- Store tokens in **milli-tokens** (units of 1/1000) as `u128` for exact arithmetic. Since growth is `t * per_second / 1000` tokens and `t`, `per_second` are integers, growth in milli-tokens (`t * per_second`) is always an integer — no floating point rounding errors.
- Keep a single `Bucket` struct with token count and last-seen timestamp per key.
- `RetryAfter` uses exact integer ceiling division.
- `tokens()` takes `&mut self` so it can refill elapsed time for existing buckets (but never creates new ones).

Let me verify the core math:
- Growth: `t` ms adds `t * per_second` milli-tokens, capped at `capacity * 1000`. ✓
- `RetryAfter`: need `n*1000 - tokens` milli-tokens at `per_second` ms/tick → `ceil(needed / per_second)`. ✓
- New bucket starts full (`capacity * 1000` milli-tokens), and since `n ≤ capacity`, `n*1000 ≤ capacity*1000`, so it always succeeds. ✓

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

struct Bucket {
    // token count stored in units of 1/1000 of a token (milli-tokens),
    // so continuous growth stays exact integer arithmetic.
    tokens: u128,
    last_seen: u64,
}

pub struct Limiter<C, K> {
    clock: C,
    capacity: u128, // in milli-tokens
    per_second: u64,
    buckets: HashMap<K, Bucket>,
}

impl<C: Clock, K: Hash + Eq> Limiter<C, K> {
    pub fn new(clock: C, capacity: u64, per_second: u64) -> Self {
        assert!(capacity >= 1, "capacity must be at least 1");
        assert!(per_second >= 1, "per_second must be at least 1");
        Limiter {
            clock,
            capacity: capacity as u128 * 1000,
            per_second,
            buckets: HashMap::new(),
        }
    }

    pub fn try_acquire(&mut self, key: K, n: u64) -> Result<(), Denied> {
        if n as u128 > self.capacity {
            return Err(Denied::TooMany);
        }
        let now = self.clock.now_ms();
        let required = n as u128 * 1000;
        let capacity = self.capacity;

        let bucket = self
            .buckets
            .entry(key)
            .or_insert_with(|| Bucket { tokens: capacity, last_seen: now });

        if now > bucket.last_seen {
            let t = (now - bucket.last_seen) as u128;
            let growth = t * (self.per_second as u128);
            bucket.tokens = (bucket.tokens + growth).min(capacity);
            bucket.last_seen = now;
        }

        if bucket.tokens >= required {
            bucket.tokens -= required;
            Ok(())
        } else {
            let needed = required - bucket.tokens;
            let ms = (needed + self.per_second as u128 - 1) / self.per_second as u128;
            Err(Denied::RetryAfter(ms as u64))
        }
    }

    pub fn tokens(&mut self, key: &K) -> u64 {
        if let Some(bucket) = self.buckets.get_mut(key) {
            let now = self.clock.now_ms();
            if now > bucket.last_seen {
                let t = (now - bucket.last_seen) as u128;
                let growth = t * (self.per_second as u128);
                bucket.tokens = (bucket.tokens + growth).min(self.capacity);
                bucket.last_seen = now;
            }
            (bucket.tokens / 1000) as u64
        } else {
            self.capacity as u64 / 1000
        }
    }

    pub fn buckets(&self) -> usize {
        self.buckets.len()
    }

    pub fn forget_full(&mut self) {
        let capacity = self.capacity;
        self.buckets.retain(|_, b| b.tokens < capacity);
    }
}
```