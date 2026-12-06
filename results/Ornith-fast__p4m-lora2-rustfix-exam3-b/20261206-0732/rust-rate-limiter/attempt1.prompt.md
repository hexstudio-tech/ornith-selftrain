# Task

# Rate limiter

Implement a token-bucket rate limiter, one bucket per key, that reads the time from a clock given by the user.

```rust
pub trait Clock {
    fn now_ms(&self) -> u64;
}
```

`Limiter::new(clock, capacity, per_second)` takes any `C: Clock`, the size of a bucket (in tokens, `u64`, at least 1) and
how many tokens a bucket gains per second (`u64`, at least 1).

- A bucket for a new key starts full.
- Tokens grow continuously: in `t` milliseconds a bucket gains `t * per_second / 1000` tokens, fractions included (they
  are kept and add up), but never more than `capacity`. If the clock goes back, no time has passed.
- `.try_acquire(key, n)`:
  - `Ok(())` if the bucket has at least `n` tokens; they are taken away;
  - `Err(Denied::TooMany)` if `n` is greater than `capacity`, without touching the bucket;
  - otherwise `Err(Denied::RetryAfter(ms))`: the smallest whole number of milliseconds after which the bucket will have
    `n` tokens. Nothing is taken.
- `.tokens(key)` is the number of whole tokens the bucket has now (`capacity` for a key never seen). It does not create the
  bucket.
- `.buckets()` is the number of keys seen so far, and `.forget_full()` drops the buckets that are full now (so their keys
  count as new again).


# Editable files

src/lib.rs
```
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
}
```


# Read-only files (for reference, do not edit)

Cargo.toml
```
[package]
name = "rate-limiter"
version = "0.1.0"
edition = "2021"
```


Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.