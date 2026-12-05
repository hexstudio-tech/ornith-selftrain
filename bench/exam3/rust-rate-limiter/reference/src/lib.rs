use std::collections::HashMap;

pub trait Clock {
    fn now_ms(&self) -> u64;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Denied {
    TooMany,
    RetryAfter(u64),
}

/// Amounts are kept in thousandths of a token: one millisecond adds exactly `per_second` of them.
struct Bucket {
    milli: u64,
    at: u64,
}

pub struct Limiter<C> {
    clock: C,
    capacity: u64,
    per_second: u64,
    buckets: HashMap<String, Bucket>,
}

impl<C: Clock> Limiter<C> {
    pub fn new(clock: C, capacity: u64, per_second: u64) -> Self {
        assert!(capacity > 0 && per_second > 0);
        Limiter { clock, capacity, per_second, buckets: HashMap::new() }
    }

    fn level(&self, b: &Bucket, now: u64) -> u64 {
        let gained = now.saturating_sub(b.at).saturating_mul(self.per_second);
        b.milli.saturating_add(gained).min(self.capacity * 1000)
    }

    pub fn try_acquire(&mut self, key: &str, n: u64) -> Result<(), Denied> {
        if n > self.capacity {
            return Err(Denied::TooMany);
        }
        let now = self.clock.now_ms();
        let full = self.capacity * 1000;
        let b = self.buckets.entry(key.to_string()).or_insert(Bucket { milli: full, at: now });
        let gained = now.saturating_sub(b.at).saturating_mul(self.per_second);
        b.milli = b.milli.saturating_add(gained).min(full);
        b.at = b.at.max(now);
        let need = n * 1000;
        if b.milli >= need {
            b.milli -= need;
            Ok(())
        } else {
            Err(Denied::RetryAfter((need - b.milli).div_ceil(self.per_second)))
        }
    }

    pub fn tokens(&self, key: &str) -> u64 {
        let now = self.clock.now_ms();
        self.buckets.get(key).map_or(self.capacity, |b| self.level(b, now) / 1000)
    }

    pub fn buckets(&self) -> usize {
        self.buckets.len()
    }

    pub fn forget_full(&mut self) {
        let now = self.clock.now_ms();
        let full = self.capacity * 1000;
        let keep: Vec<String> =
            self.buckets.iter().filter(|(_, b)| self.level(b, now) < full).map(|(k, _)| k.clone()).collect();
        self.buckets.retain(|k, _| keep.contains(k));
    }
}
