Looking at this problem, I need to implement a token-bucket rate limiter with continuous token growth, fractional token tracking, and precise `RetryAfter` computation.

Let me analyze the key design decisions:
- Track tokens as `f64` to preserve fractional growth
- Store `last_update` time to handle continuous growth and backward clock
- For `RetryAfter`, use exact integer arithmetic to avoid floating-point boundary errors
- For `forget_full`, recompute each bucket's current tokens and drop those at capacity

Here's my implementation:

src/lib.rs
```rust
pub trait Clock {
    fn now_ms(&self) -> u64;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Denied {
    TooMany,
    RetryAfter(u64),
}

struct Bucket {
    // token count expressed in thousandths of a token, kept as an exact integer
    tokens_milli: u128,
    last_update: u64,
}

impl Bucket {
    fn new(capacity_milli: u128) -> Self {
        Bucket {
            tokens_milli: capacity_milli,
            last_update: 0,
        }
    }

    fn refill(&mut self, now: u64, per_second_milli: u128) {
        if now > self.last_update {
            let elapsed = (now - self.last_update) as u128;
            let gained = elapsed * per_second_milli;
            self.tokens_milli = (self.tokens_milli + gained).min(self.capacity_milli());
            self.last_update = now;
        }
    }

    fn capacity_milli(&self) -> u128 {
        // placeholder, overwritten by Limiter; see below
        self.tokens_milli
    }

    fn tokens(&self) -> u64 {
        (self.tokens_milli / 1000) as u64
    }
}

pub struct Limiter<C> {
    clock: C,
    capacity: u64,
    capacity_milli: u128,
    per_second_milli: u128,
    buckets: std::collections::HashMap<Vec<u8>, Bucket>,
}

impl<C: Clock> Limiter<C> {
    pub fn new(clock: C, capacity: u64, per_second: u64) -> Self {
        assert!(capacity >= 1, "capacity must be at least 1");
        assert!(per_second >= 1, "per_second must be at least 1");
        Limiter {
            clock,
            capacity,
            capacity_milli: capacity as u128 * 1000,
            per_second_milli: per_second as u128 * 1000,
            buckets: std::collections::HashMap::new(),
        }
    }

    fn refill(&mut self, key: &[u8], now: u64) {
        let bucket = self.buckets.entry(key.to_vec()).or_insert_with(|| {
            Bucket::new(self.capacity_milli)
        });
        bucket.refill(now, self.per_second_milli);
    }

    pub fn try_acquire(&mut self, key: impl AsRef<[u8]>, n: u64) -> Result<(), Denied> {
        let key = key.as_ref();
        // TooMany is checked before touching the bucket.
        if n > self.capacity {
            return Err(Denied::TooMany);
        }

        let now = self.clock.now_ms();
        self.refill(key, now);

        let n_milli = n as u128 * 1000;
        let bucket = self.buckets.get_mut(key).unwrap();

        if bucket.tokens_milli >= n_milli {
            bucket.tokens_milli -= n_milli;
            Ok(())
        } else {
            let needed_milli = n_milli - bucket.tokens_milli;
            // smallest ms with ms * per_second_milli >= needed_milli
            let ms = (needed_milli + self.per_second_milli - 1) / self.per_second_milli;
            Err(Denied::RetryAfter(ms as u64))
        }
    }

    pub fn tokens(&self, key: impl AsRef<[u8]>) -> u64 {
        let key = key.as_ref();
        match self.buckets.get(key) {
            None => self.capacity,
            Some(bucket) => {
                let now = self.clock.now_ms();
                let mut b = bucket.clone();
                b.refill(now, self.per_second_milli);
                b.tokens()
            }
        }
    }

    pub fn buckets(&self) -> usize {
        self.buckets.len()
    }

    pub fn forget_full(&mut self) {
        let now = self.clock.now_ms();
        self.buckets
            .retain(|_, bucket| {
                let mut b = bucket.clone();
                b.refill(now, self.per_second_milli);
                b.tokens_milli != self.capacity_milli
            });
    }
}
```

Wait, I need to double-check the `Bucket::capacity_milli` — I left it as a placeholder that returns the wrong thing. Let me fix that by storing capacity in the Bucket or passing it properly. Let me refine:

src/lib.rs
```rust
pub trait Clock {
    fn now_ms(&self) -> u64;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Denied {
    TooMany,
    RetryAfter(u64),
}

struct Bucket {
    tokens_milli: u128,
    last_update: u64,
}

impl Bucket {
    fn new(tokens_milli: u128, last_update: u64) -> Self {
        Bucket {
            tokens_milli,
            last_update,
        }
    }

    fn refill(&mut self, now: u64, per_second_milli: u128, capacity_milli: u128) {
        if now > self.last_update {
            let elapsed = (now - self.last_update) as u128;
            let gained = elapsed * per_second_milli;
            self.tokens_milli = (self.tokens_milli + gained).min(capacity_milli);
            self.last_update = now;
        }
    }

    fn tokens(&self) -> u64 {
        (self.tokens_milli / 1000) as u64
    }
}

pub struct Limiter<C> {
    clock: C,
    capacity: u64,
    capacity_milli: u128,
    per_second_milli: u128,
    buckets: std::collections::HashMap<Vec<u8>, Bucket>,
}

impl<C: Clock> Limiter<C> {
    pub fn new(clock: C, capacity: u64, per_second: u64) -> Self {
        assert!(capacity >= 1, "capacity must be at least 1");
        assert!(per_second >= 1, "per_second must be at least 1");
        Limiter {
            clock,
            capacity,
            capacity_milli: capacity as u128 * 1000,
            per_second_milli: per_second as u128 * 1000,
            buckets: std::collections::HashMap::new(),
        }
    }

    fn refill(&mut self, key: &[u8], now: u64) {
        let bucket = self
            .buckets
            .entry(key.to_vec())
            .or_insert_with(|| Bucket::new(self.capacity_milli, now));
        bucket.refill(now, self.per_second_milli, self.capacity_milli);
    }

    pub fn try_acquire(&mut self, key: impl AsRef<[u8]>, n: u64) -> Result<(), Denied> {
        let key = key.as_ref();
        if n > self.capacity {
            return Err(Denied::TooMany);
        }

        let now = self.clock.now_ms();
        self.refill(key, now);

        let n_milli = n as u128 * 1000;
        let bucket = self.buckets.get_mut(key).unwrap();

        if bucket.tokens_milli >= n_milli {
            bucket.tokens_milli -= n_milli;
            Ok(())
        } else {
            let needed_milli = n_milli - bucket.tokens_milli;
            let ms = (needed_milli + self.per_second_milli - 1) / self.per_second_milli;
            Err(Denied::RetryAfter(ms as u64))
        }
    }

    pub fn tokens(&self, key: impl AsRef<[u8]>) -> u64 {
        let key = key.as_ref();
        match self.buckets.get(key) {
            None => self.capacity,
            Some(bucket) => {
                let now = self.clock.now_ms();
                let mut b = bucket.clone();
                b.refill(now, self.per_second_milli, self.capacity_milli);
                b.tokens()
            }
        }
    }

    pub fn buckets(&self) -> usize {
        self.buckets.len()
    }

    pub fn forget_full(&mut self) {
        let now = self.clock.now_ms();
        self.buckets
            .retain(|_, bucket| {
                let mut b = bucket.clone();
                b.refill(now, self.per_second_milli, self.capacity_milli);
                b.tokens_milli != self.capacity_milli
            });
    }
}
```