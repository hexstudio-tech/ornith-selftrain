use std::collections::HashMap;

pub trait Clock {
    fn now_ms(&self) -> u64;
}

#[derive(Debug)]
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

pub struct Limiter<C> {
    clock: C,
    capacity: u128,
    per_second: u64,
    buckets: HashMap<&str, Bucket>,
}

impl<C: Clock> Limiter<C> {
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

    pub fn try_acquire(&mut self, key: &str, n: u64) -> Result<(), Denied> {
        if n as u128 > self.capacity {
            return Err(Denied::TooMany);
        }
        let now = self.clock.now_ms();
        let required = n as u128 * 1000;
        let capacity = self.capacity;
        let per_second = self.per_second;

        let bucket = self
            .buckets
            .entry(key)
            .or_insert_with(|| Bucket { tokens: capacity, last_seen: now });

        if now > bucket.last_seen {
            let t = (now - bucket.last_seen) as u128;
            let growth = t * (per_second as u128);
            bucket.tokens = (bucket.tokens + growth).min(capacity);
            bucket.last_seen = now;
        }

        if bucket.tokens >= required {
            bucket.tokens -= required;
            Ok(())
        } else {
            let needed = required - bucket.tokens;
            let ms = (needed + per_second as u128 - 1) / per_second as u128;
            Err(Denied::RetryAfter(ms as u64))
        }
    }

    pub fn tokens(&mut self, key: &str) -> u64 {
        let now = self.clock.now_ms();
        let capacity = self.capacity;
        let per_second = self.per_second;
        if let Some(bucket) = self.buckets.get_mut(key) {
            if now > bucket.last_seen {
                let t = (now - bucket.last_seen) as u128;
                let growth = t * (per_second as u128);
                bucket.tokens = (bucket.tokens + growth).min(capacity);
                bucket.last_seen = now;
            }
            (bucket.tokens / 1000) as u64
        } else {
            capacity as u64 / 1000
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
