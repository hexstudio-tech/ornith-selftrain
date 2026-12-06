# Retry

Write `retry`, which calls an operation until it succeeds or a policy gives up, without real sleeping (the caller passes
the function that waits).

```rust
pub fn retry<T, E, Op, Wait>(policy: &Policy, op: Op, wait: Wait) -> Result<T, Failure<E>>
where
    Op: FnMut(u32) -> Result<T, E>,   // receives the attempt number, from 1
    Wait: FnMut(Duration),
```

- `Policy { max_attempts, base, factor, max_delay, retry_if }`: `max_attempts: u32` (at least 1 attempt is always made),
  `base: Duration`, `factor: u32`, `max_delay: Duration`, and `retry_if: Option<fn(&str) -> bool>` deciding from the error
  text whether to try again (`None`: always). Build one with `Policy::new(max_attempts, base)` (factor 2, max delay 60 s,
  no filter) and the chainable `.factor(f)`, `.max_delay(d)`, `.retry_if(f)`.
- Before attempt `n` (n ≥ 2) `retry` calls `wait` once with `base * factor^(n-2)`, capped at `max_delay` (no overflow
  panic even for many attempts: the delay simply stays at the cap).
- `E: std::fmt::Display`; `retry_if` gets `err.to_string()`. When an error is not retryable, `retry` stops at once.
- On failure: `Failure { attempts, last: E, gave_up }` where `gave_up` is `GaveUp::Exhausted` (all attempts used) or
  `GaveUp::NotRetryable`. `Failure<E>` prints as `failed after 3 attempts: <last error>` and is a standard error when `E` is
  one (`E: std::error::Error`).
- `op` and `wait` are `FnMut`: they may change captured state (counters, logs).
