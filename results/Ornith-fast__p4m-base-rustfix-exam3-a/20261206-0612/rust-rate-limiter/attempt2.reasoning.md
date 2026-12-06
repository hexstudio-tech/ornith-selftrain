The tests are passing `&str` directly, not `String`. So the key type `K` is being inferred as `String` in some places but the tests use `&str`. 

The issue is that my generic `K` defaults to `String`, and the tests call with `&str`. So I need to make the methods accept `&str` or make the key type work with `&str`.

Wait, but the tests use `"a".to_string()` in some places and `"a"` in others. Let me look more carefully.

The error says:
```
l.try_acquire("b", 2).unwrap();
   ^^^ expected `String`, found `&str`
```

So the test passes `&str` but the method expects `String`. This means the tests expect the key type to be `&str` OR the methods should accept `&str` directly.

But wait, there are also lines like `l.try_acquire("a".to_string(), 1)` - so some use `.to_string()`. Hmm, that's confusing. Let me re-read.

Actually the first line shown is:
```
uire("a".to_string(), 1).unwrap();
    |                      ++++++++++++
```

This is a truncated line, probably `l.try_acquire("a".to_string(), 1).unwrap();`. So this one uses `.to_string()`.

But then:
```
l.try_acquire("b", 2).unwrap();
```
uses `&str`.

So the test file mixes both. That means the method must accept both `&str` and `String`. The way to do this is to accept `impl Into<String>` or `K: Into<String>`, or to accept `&str` directly.

Wait, but if I accept `&str`, then `.to_string()` wouldn't work because you can't pass a `String` where `&str` is expected (well, you'd need `&`... actually `String` derefs to `str`, so `&String` coerces to `&str`? Let me think).

Actually, `l.try_acquire("a".to_string(), 1)` - if the method signature is `fn try_acquire(&mut self, key: &str, n)`, then passing a `String` (owned) won't work because you'd need `&String` or `&str`. You can't pass an owned `String` to a `&str` parameter directly.

Hmm, but `l.try_acquire("b", 2)` passes `&str` which works with `&str` param.

So the two cases:
1. `try_acquire("a".to_string(), 1)` - passes owned `String`
2. `try_acquire("b", 2)` - passes `&str`

For both to work, the parameter should be `impl Into<String>`. Because:
- `String: Into<String>` ✓
- `&str: Into<String>` ✓ (via `From<&str> for String`)

So `fn try_acquire(&mut self, key: impl Into<String>, n: u64)`.

Similarly for `tokens`:
1. `l.tokens("b")` - passes `&str`
2. (need to check if there's a `.to_string()` case for tokens)

If tokens also needs to accept both, use `impl Into<String>`.

But wait, `tokens` takes `&K` currently. If I change to `impl Into<String>`, then `l.tokens("b")` works with `&str`.

Let me reconsider. The cleanest approach: make everything work with `String` keys internally, and accept `impl Into<String>` at the public API.

Let me rewrite:

```rust
pub fn tokens(&self, key: impl Into<String>) -> u64 {
    let k = key.into();
    match self.buckets.get(&k) {
        Some((stored, last)) => {
            let now = self.clock.now_ms();
            let elapsed = now.saturating_sub(*last);
            let current = (*stored + elapsed as u128 * self.per_second).min(self.capacity_milli);
            (current / 1000) as u64
        }
        None => self.capacity,
    }
}

pub fn try_acquire(&mut self, key: impl Into<String>, n: u64) -> Result<(), Denied> {
    let k = key.into();
    if n > self.capacity {
        return Err(Denied::TooMany);
    }
    ...
}

pub fn buckets(&self) -> usize {
    self.buckets.len()
}

pub fn forget_full(&mut self) {
    ...
}
```

But wait, there might be an issue with `try_acquire` when `n > capacity` — the spec says "without touching the bucket". But if I call `key.into()` before checking, that's fine, it doesn't touch the bucket. Good.

Actually, let me reconsider whether to check `n > capacity` before or after. The spec says:
- `Err(Denied::TooMany)` if `n` is greater than `capacity`, without touching the bucket.

So I check `n > self.capacity` first, return error, don't touch bucket. Good. My current code does `let k = key.into();` then checks. That's fine since into() doesn't touch the bucket.

But actually, should I even convert the key if n > capacity? It doesn't matter functionally. But to be safe and match "without touching the bucket", I'll check n first.

Let me reconsider the generic parameter. Should I keep `K` generic? The tests use `&str` and `String`. If I make it `impl Into<String>`, then internally keys are `String`. That should work.

But wait — is there any test that uses a different key type? Let me think about what tests might exist. The error messages show `String` and `&str`. Let me just use `impl Into<String>`.

Actually, let me reconsider. Maybe the tests use `String` for `try_acquire` and `&str` for `tokens`? No, the errors show both types for both methods:
- `try_acquire("b", 2)` - &str
- `try_acquire("a".to_string(), 1)` - String
- `tokens("b")` - &str
- `tokens("k")` - &str

So `try_acquire` gets both `&str` and `String`. `tokens` gets `&str` (at least). To be safe, make both accept `impl Into<String>`.

Let me rewrite the whole file without the generic `K`, using `String` internally and `impl Into<String>` for public methods.

Let me write it out:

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

    pub fn tokens(&self, key: impl Into<String>) -> u64 {
        let k = key.into();
        match self.buckets.get(&k) {
            Some((stored, last)) => {
                let now = self.clock.now_ms();
                let elapsed = now.saturating_sub(*last);
                let current = (*stored + elapsed as u128 * self.per_second).min(self.capacity_milli);
                (current / 1000) as u64
            }
            None => self.capacity,
        }
    }

    pub fn try_acquire(&mut self, key: impl Into<String>, n: u64) -> Result<(), Denied> {
        if n > self.capacity {
            return Err(Denied::TooMany);
        }
        let k = key.into();
        let now = self.clock.now_ms();
        let capacity_milli = self.capacity_milli;
        let per_second = self.per_second;

        let entry = self.buckets.entry(k).or_insert_with(|| (capacity_milli, now));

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
            let diff = need - current;
            let ms = (diff + per_second - 1) / per_second;
            Err(Denied::RetryAfter(ms as u64))
        }
    }

    pub fn buckets(&self) -> usize {
        self.buckets.len()
    }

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

Wait, there's a subtle issue with `try_acquire` and the "without touching the bucket" for TooMany. Since I check `n > capacity` before converting the key and touching the bucket, that's fine.

But there's a borrow issue: `self.buckets.entry(k)` where `k` is `String` (owned), and I also read `self.capacity_milli` and `self.per_second`. Let me check the borrow checker.

I have:
```rust
let capacity_milli = self.capacity_milli;
let per_second = self.per_second;
```
before `self.buckets.entry(k)`. These are copies (u128 is Copy), so no borrow conflict. Good.

Actually wait, `n as u128` - n is u64, and capacity is u64. `n > self.capacity` compares u64. Good.

Let me double check the `try_acquire` for the case where `n == capacity`. need = capacity * 1000 = capacity_milli. If bucket is full, current = capacity_milli >= need, so it succeeds and sets entry.0 = 0. Good.

Now, one concern: the test at line 135 does `l.try_acquire("k", 1_000_000)` with capacity presumably 1_000_000. And `l.tokens("k")` returns 1_000_000. So capacity is 1_000_000. n = 1_000_000 which equals capacity, so not TooMany. Good.

Let me verify the `&K` issue is gone. Now `tokens` takes `impl Into<String>`, so `l.tokens("b")` works with `&str`. Good.

Now, is there any concern about `impl Into<String>` requiring the borrow checker to not complain? `key.into()` creates a new String. Fine.

Let me also double-check: could the tests use a `&'static str` literal which is `&str`? Yes, `"b"` is `&'static str`. `&str: Into<String>` ✓.

I think this is correct. Let me also reconsider whether the generic was needed. The original signature in the prompt was `pub struct Limiter<C>` (no K). So the intended design is `String` keys. My addition of `K` generic was the problem. Let me revert to just `C`.

Let me finalize.

Actually, let me reconsider one thing about `forget_full`. The spec says "drops the buckets that are full now". A bucket is full if current == capacity_milli. My retain keeps buckets where current != capacity_milli, i.e., removes full ones. Good.

But there's a subtle point: what if a bucket was created but is exactly full? It would be removed by forget_full. That's correct per spec.

Also, what about a bucket that just got created via try_acquire and is full? It's in the map. forget_full would remove it. Fine.

Let me also reconsider: the spec says `.tokens(key)` returns `capacity` for a key never seen, and "does not create the bucket". My implementation returns self.capacity for None without inserting. Good.

Now let me also verify the RetryAfter calculation with an example. Suppose capacity=3, per_second=1000 (1 token/ms... wait per_second=1000 means 1000 tokens/sec = 1 token/ms). Bucket starts full = 3 tokens = 3000 milli. 

Suppose we acquire 1 token at t=0: current=3000, need=1000, current>=need, entry.0 = 2000, last=0.

At t=0 again acquire 1: current = 2000 + 0 = 2000, need=1000, ok, entry.0=1000.

At t=0 acquire 1 again: current=1000, need=1000, ok, entry.0=0.

At t=0 acquire 1 again: current = 0 + 0 = 0, need = 1000, current < need. diff = 1000, ms = (1000 + 1000 - 1)/1000 = 1999/1000 = 1. So RetryAfter(1). At t=1, current = 0 + 1*1000 = 1000, need=1000, ok. Correct.

Good.

Now let me reconsider potential overflow. capacity up to u64::MAX? capacity_milli = capacity as u128 * 1000. If capacity is near u64::MAX (~1.8e19), *1000 = 1.8e22, u128 max ~3.4e38, fine. elapsed as u128 * per_second: elapsed up to u64::MAX (~1.8e19), per_second up to u64::MAX (~1.8e19), product ~3.4e38, which is within u128 range (max 3.4e38). Actually 1.8e19 * 1.8e19 = 3.24e38, and u128 max is ~3.4e38. So it's close but fits. But realistically elapsed won't be that large. To be safe, I could saturating_mul. Let me use saturating_mul to avoid any overflow risk.

Actually, elapsed as u128 * per_second could overflow if both are near u64::MAX. Let me use `elapsed.saturating_mul(per_second)` to be safe. And for the capacity check, `.min(capacity_milli)` handles the value, but the multiplication itself could overflow before min. So saturating_mul is safer.

Let me update:
```rust
let current = (*stored + elapsed.saturating_mul(per_second)).min(capacity_milli);
```

And for `need = n as u128 * 1000` — n is u64, n as u128 * 1000 could overflow if n near u64::MAX. But n <= capacity (checked), and capacity * 1000 = capacity_milli which fits in u128. So `n as u128 * 1000` where n <= capacity, so n*1000 <= capacity*1000 = capacity_milli, fits. Actually n <= capacity means n as u128 * 1000 <= capacity as u128 * 1000 = capacity_milli. So no overflow. Good. But to be extra safe I could use saturating_mul too. Let me keep it simple but correct.

Actually, since n <= capacity is guaranteed (we return TooMany otherwise), `n as u128 * 1000 <= capacity_milli`, safe.

Let me finalize the code with saturating_mul for the elapsed computation.

Let me write the final version.