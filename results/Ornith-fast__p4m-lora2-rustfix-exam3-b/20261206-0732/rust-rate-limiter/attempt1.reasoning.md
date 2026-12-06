Let me analyze this task carefully.

I need to implement a token-bucket rate limiter in Rust. Let me understand the requirements:

1. `Clock` trait with `now_ms(&self) -> u64`
2. `Denied` enum with `TooMany` and `RetryAfter(u64)` variants
3. `Limiter<C>` struct

Let me think about the design:

`Limiter::new(clock, capacity, per_second)`:
- Takes any `C: Clock`
- `capacity`: size of bucket in tokens (u64, at least 1)
- `per_second`: how many tokens a bucket gains per second (u64, at least 1)

Bucket behavior:
- A bucket for a new key starts full.
- Tokens grow continuously: in `t` milliseconds a bucket gains `t * per_second / 1000` tokens, fractions included (kept and add up), but never more than `capacity`. If clock goes back, no time passed.
- `.try_acquire(key, n)`:
  - `Ok(())` if bucket has at least `n` tokens; taken away
  - `Err(Denied::TooMany)` if `n` > capacity, without touching bucket
  - otherwise `Err(Denied::RetryAfter(ms))`: smallest whole number of ms after which bucket will have `n` tokens. Nothing taken.
- `.tokens(key)`: number of whole tokens the bucket has now (capacity for key never seen). Does not create bucket.
- `.buckets()`: number of keys seen so far
- `.forget_full()`: drops buckets that are full now (so their keys count as new again)

Let me think about the data structures. I need:
- A clock
- capacity
- per_second
- A map from key to bucket state

For the bucket state, I need to track:
- The current token count (as a float or with fractional tracking)
- The last time the bucket was updated

Since tokens can have fractions that are kept and add up, I should use a floating point or a fixed-point representation. Let me use `f64` for the token count.

Actually, let me think about precision. The tokens grow as `t * per_second / 1000`. If I use f64, that should be fine for most cases.

Let me think about the bucket struct:
```rust
struct Bucket {
    tokens: f64,
    last_update: u64,
}
```

When we acquire or check tokens, we first update the bucket based on elapsed time.

Let me write the update logic:
```rust
fn update(&mut self, key, now) {
    let bucket = self.buckets.get_mut(&key).unwrap();
    if now > bucket.last_update {
        let t = now - bucket.last_update;
        let gained = t as f64 * self.per_second as f64 / 1000.0;
        bucket.tokens = (bucket.tokens + gained).min(self.capacity as f64);
        bucket.last_update = now;
    }
    // if now <= last_update, no time passed
}
```

Now for `try_acquire(key, n)`:
- If `n > capacity`: return `Err(Denied::TooMany)` without touching bucket. So I should check this BEFORE updating the bucket.
- Otherwise, update the bucket, then:
  - If `tokens >= n`: subtract n, return `Ok(())`
  - Else: compute RetryAfter. The number of tokens needed is `n - tokens`. The rate is `per_second / 1000` tokens per ms. So time needed = `(n - tokens) / (per_second / 1000)` ms = `(n - tokens) * 1000 / per_second` ms. We need the smallest whole number of ms after which the bucket will have `n` tokens.

Let me think about the RetryAfter calculation carefully. After `ms` milliseconds, the bucket will have `tokens + ms * per_second / 1000` tokens. We need this to be `>= n`. So:
`ms * per_second / 1000 >= n - tokens`
`ms >= (n - tokens) * 1000 / per_second`

The smallest whole number of ms is `ceil((n - tokens) * 1000 / per_second)`.

But we need to be careful with floating point. Let me think.

Actually, let me reconsider. The tokens are continuous. After `ms` whole milliseconds, the bucket has `tokens + ms * per_second / 1000` tokens. We want the smallest `ms` such that this is `>= n`.

`ms * per_second / 1000 >= n - tokens`
`ms >= (n - tokens) * 1000 / per_second`

So `ms = ceil((n - tokens) * 1000 / per_second)`.

Let me use integer/fraction arithmetic to avoid floating point issues. Let `needed = n - tokens` (this is a positive f64). We want smallest integer `ms` such that `ms * per_second / 1000 >= needed`, i.e., `ms * per_second >= needed * 1000`, i.e., `ms >= needed * 1000 / per_second`.

Hmm, but `needed` is a float. Let me think about whether to use f64 throughout.

Actually, let me reconsider the whole approach. Maybe I should keep tokens as f64 and compute RetryAfter with f64, then ceil.

Let me think about potential edge cases:
- `needed` could be exactly divisible. E.g., `needed * 1000 / per_second = 5.0` exactly. Then `ceil(5.0) = 5`. But floating point might give `4.9999999` or `5.0000001`. Hmm.

Let me think about using exact arithmetic. The tokens gained is `t * per_second / 1000`. If I track tokens as a fraction with denominator 1000, then tokens = `whole_tokens * 1000 + fractional_parts` / 1000... this gets complicated.

Actually, let me reconsider. Let me track the token count as an f64. The issue is precision.

Let me think about the RetryAfter more carefully. We want the smallest integer `ms >= 0` such that after `ms` ms, tokens >= n.

Current tokens = `T` (f64). We need `T + ms * per_second / 1000 >= n`.
`ms * per_second / 1000 >= n - T`
`ms * per_second >= (n - T) * 1000`
`ms >= (n - T) * 1000 / per_second`

Let `needed = n - T`. Since we're in the else branch, `T < n`, so `needed > 0`.

`ms = ceil(needed * 1000 / per_second)`.

To avoid floating point issues, I can compute this using integer arithmetic if I represent `needed` exactly. But `needed` is `n - T` where `T` is f64.

Hmm, let me think differently. Let me track tokens as f64 but be careful.

Actually, maybe I should track the "tokens" as a rational number. Let me think...

Alternative: track tokens as f64, and for RetryAfter, compute using f64 and add a small epsilon before ceil, or use a careful rounding.

Actually, let me reconsider. The problem says "the smallest whole number of milliseconds after which the bucket will have n tokens". 

Let me think about what "will have n tokens" means. After `ms` milliseconds, tokens = `T + ms * per_second / 1000`. We need this `>= n`.

Let me use exact arithmetic. `T` is the current token count. But `T` itself was computed from previous gains, which are `t * per_second / 1000`. So `T` is a sum of terms each of the form `t_i * per_second / 1000`. 

Hmm, this is getting complicated. Let me just use f64 and handle the edge case with a small epsilon.

Actually wait. Let me reconsider. Let me think about whether f64 precision is adequate.

The values involved: `capacity` and `per_second` are u64. `n` is u64. `t` (time diff) is u64. 

`gained = t * per_second / 1000`. If `t` and `per_second` are large, `t * per_second` could overflow u64, but as f64 it's fine (f64 can represent up to ~1e308).

For RetryAfter: `needed = n - T`. `n` is up to capacity (u64). `T` is between 0 and capacity. So `needed` is between 0 and capacity.

`needed * 1000 / per_second`. This is at most `capacity * 1000 / per_second`.

Let me just compute `ms = (needed * 1000.0 / per_second as f64).ceil() as u64`.

The concern is when `needed * 1000 / per_second` is exactly an integer but floating point gives something slightly less. Let me think about when this happens.

`needed = n - T`. If `T` is such that `needed * 1000 / per_second` is an integer `k`, then `needed = k * per_second / 1000`. 

Hmm, for this to be exact in f64... it's tricky. Let me think about a cleaner approach.

Let me track tokens as an exact rational: numerator and denominator. Actually, let me track tokens in units of "thousandths of a token" or use a different approach.

Wait, actually the cleanest approach: track the token count as f64, but also think about whether the fractional part matters for RetryAfter.

Let me reconsider. Let me track tokens as f64. For RetryAfter, I'll compute:

```rust
let needed = n as f64 - bucket.tokens; // > 0
let ms = (needed * 1000.0 / per_second as f64).ceil();
```

To handle the floating point edge case, I could round to a reasonable precision. But let me think about whether there's a cleaner exact approach.

Exact approach: Let me represent the token count as a fraction. Actually, here's an idea. Let me track `tokens` as f64, but for the RetryAfter computation, I want exactness.

Hmm, let me reconsider. The tokens gained in `t` ms is `t * per_second / 1000`. This is a rational number. If I track the token count as a fraction `p/q` in lowest terms... the denominator would always divide 1000 (since each gain is `t * per_second / 1000`, and `per_second` is fixed). Wait, not exactly, because of the cap at capacity.

Actually, let me think. Without the cap, after several updates, tokens = sum of `t_i * per_second / 1000` = `per_second / 1000 * sum(t_i)` = `per_second * total_t / 1000`. So tokens = `per_second * total_t / 1000` where `total_t` is the total elapsed time (if never capped and always increasing).

But with the cap, it's more complex. And with acquires, tokens get reduced.

Let me just use f64 and be careful. Actually, let me reconsider using a fixed-point representation.

Let me track tokens as an integer number of "millitokens" (thousandths of a token)? No wait, that loses precision for the continuous growth.

Hmm, actually the growth is `t * per_second / 1000`. If `t` is in ms and `per_second` is tokens per second, then in `t` ms we get `t/1000 * per_second` tokens. This is exactly `t * per_second / 1000` tokens. This is a rational number with denominator dividing 1000.

So if I track tokens as a fraction with denominator 1000, i.e., track `tokens_milli = tokens * 1000` as an integer... but wait, `t * per_second` might not be divisible by 1000, so `tokens_milli = t * per_second` could be any integer. Let me track `tokens` as `f64` OR as a rational.

Let me track tokens as f64. The gain per update is `t * per_second / 1000` as f64. This is exact enough for f64 (which has 52 bits of mantissa, ~15-16 decimal digits).

For RetryAfter, let me think about the exact computation. I want the smallest integer `ms` such that:
`T + ms * per_second / 1000 >= n`

where `T` is the current token count (f64). 

Rearranging: `ms * per_second / 1000 >= n - T`, i.e., `ms * per_second >= 1000 * (n - T)`.

Now, `1000 * (n - T)` — if I could compute this exactly... `T` is f64, so `n - T` is f64, and `1000 * (n - T)` is f64.

Hmm. Let me think about whether I can avoid the floating point issue entirely by tracking tokens more precisely.

Alternative approach: track tokens as f64, but for RetryAfter, use the fact that we can compute it exactly if we know the exact token count.

Actually, you know what, let me just track the token count as f64 and accept the tiny floating point imprecision, but handle the ceil carefully.

Let me think about the specific edge case. Suppose `per_second = 1000` (1 token per ms). Then after `ms` ms, we gain `ms` tokens. If `T = 2.5` and `n = 5`, then `needed = 2.5`, `ms = ceil(2.5 * 1000 / 1000) = ceil(2.5) = 3`. After 3 ms, tokens = 2.5 + 3 = 5.5 >= 5. ✓. After 2 ms, tokens = 4.5 < 5. ✓. So ms = 3. Correct.

Suppose `per_second = 1000`, `T = 2.0`, `n = 5`. `needed = 3.0`, `ms = ceil(3.0) = 3`. After 3 ms, tokens = 5.0 >= 5. ✓. Correct.

The issue is if `needed * 1000 / per_second` computes to `2.9999999` when it should be `3.0`. Then `ceil` gives `3`, which is correct! Wait, `ceil(2.9999999) = 3`. And if it computes to `3.0000001`, `ceil = 4`, which is wrong (should be 3).

So the problematic case is when the true value is an integer `k` but f64 gives `k + epsilon`. Then `ceil` gives `k+1`, wrong.

To handle this, I can subtract a tiny epsilon before ceil, or round to nearest first. Let me think.

Actually, a cleaner way: compute `ms = (needed * 1000.0 / per_second as f64)`, then `ms = ms.ceil()`. To handle the case where the true value is exactly an integer, I can round `ms` to, say, 9 decimal places first, then ceil. Or I can check if `ms` is very close to an integer.

Hmm, let me think about a fully exact approach to be safe.

Exact approach using integers: Let me track the token count as a rational number. Actually, let me track it as f64 but ALSO think about the structure.

Wait, here's a cleaner idea. Let me track tokens as f64. For the RetryAfter, I want the smallest `ms` such that `T + ms * per_second / 1000 >= n`.

Equivalently, `ms * per_second >= 1000 * (n - T)`.

Let me define `needed_tokens = n - T` (f64, positive). 

I want smallest integer `ms` with `ms >= 1000 * needed_tokens / per_second`.

Let me compute this as: `ms = ceil(1000 * needed_tokens / per_second)`.

To make this robust, note that `needed_tokens = n - T`. And `T` was built from gains `t_i * per_second / 1000`. So `T = (sum of t_i) * per_second / 1000 - (acquired tokens)`... hmm, not quite because of the cap.

This is getting complicated. Let me just use f64 with a careful ceil.

Actually, let me reconsider. Let me track tokens as f64 and for RetryAfter compute:

```rust
let needed = n as f64 - bucket.tokens;
let rate = per_second as f64 / 1000.0; // tokens per ms
let ms = (needed / rate).ceil() as u64;
```

Wait, `needed / rate = needed / (per_second / 1000) = needed * 1000 / per_second`. Same thing.

To handle floating point, I'll add a tiny epsilon adjustment. Actually, let me think about whether the test cases would even hit this edge case. The problem is from a coding challenge, so they might test edge cases.

Let me think about a robust integer-based computation.

Here's the thing: the token count `T` after updates is `min(capacity, initial + sum_of_gains - acquired)`. The `sum_of_gains` is `per_second * total_elapsed / 1000`. 

Hmm, let me just track tokens as f64 and compute RetryAfter with a small epsilon to handle the boundary.

Actually, let me reconsider the whole thing. Let me use a cleaner mathematical approach.

I'll track `tokens` as f64. When computing RetryAfter:

```rust
let needed = n as f64 - bucket.tokens; // > 0
// We need ms such that tokens + ms * per_second / 1000 >= n
// ms * per_second / 1000 >= needed
// ms >= needed * 1000 / per_second
let exact_ms = needed * 1000.0 / per_second as f64;
let ms = exact_ms.ceil() as u64;
```

The floating point concern: if `exact_ms` should be exactly `k` but computes to `k + 1e-15`, then `ceil` gives `k+1`. To guard against this, I can round `exact_ms` to a reasonable number of significant digits before ceil.

Let me use: `let ms = (exact_ms + 1e-9).ceil() as u64;` — no wait, that makes it worse for the `k - epsilon` case.

Hmm. Let me think. If true value is `k` (integer):
- f64 gives `k + eps` → ceil gives `k+1` (wrong, want `k`)
- f64 gives `k - eps` → ceil gives `k` (correct)

If true value is `k + f` where `0 < f < 1`:
- ceil gives `k+1` regardless of tiny eps (correct)

So the only problem is when true value is exactly an integer and f64 rounds up. To fix, I can round to nearest integer if within epsilon:

```rust
let rounded = exact_ms.round();
if (exact_ms - rounded).abs() < 1e-6 {
    ms = rounded as u64;
} else {
    ms = exact_ms.ceil() as u64;
}
```

Hmm, but this is hacky. Let me think about whether there's an exact approach.

Exact approach: Let me track the token count as a rational number with a fixed denominator. 

Actually, here's a clean idea. Let me track `tokens` as f64, but for RetryAfter, I'll compute using the exact relationship.

Wait, I realize the issue. Let me reconsider. The token count `T` is stored as f64. When I compute `needed = n - T`, this is subject to f64 rounding. But `T` itself is a sum of `t_i * per_second / 1000` terms minus acquires.

Let me think about tracking tokens differently. What if I track the token count as an f64 but ensure that the RetryAfter computation is exact by using integer arithmetic where possible?

Alternative clean approach: Track tokens as f64. For RetryAfter, compute:

```rust
// needed tokens
let needed = n as f64 - bucket.tokens;
// ms needed = needed * 1000 / per_second
// Use integer arithmetic: we want smallest ms with ms * per_second >= needed * 1000
```

But `needed` is f64... 

OK here's another idea. Let me not store tokens as f64 but as an exact fraction. Since gains are `t * per_second / 1000`, and `per_second` is fixed, let me store the token count as a fraction `num / 1000` where `num` is... no, `t * per_second` can be large.

Hmm, let me reconsider. Let me store tokens as f64. I think for practical purposes, f64 has enough precision. The main concern is the exact-integer boundary. Let me handle it with a robust method.

Actually, let me reconsider the problem from scratch. Let me think about what values are realistic.

`capacity`, `per_second`, `n` are u64. In tests, they're probably small (like capacity=5, per_second=1000, n=3). Time `t` is u64 ms.

For the RetryAfter, `needed * 1000 / per_second`. With small values, f64 is exact. The boundary issue arises when `needed * 1000` is exactly divisible by `per_second`.

Let me think about whether I can compute this exactly using integer arithmetic.

Key insight: The token count, before any acquire, is `per_second * total_elapsed_ms / 1000` (capped at capacity). But acquires reduce it. So the token count isn't simply related to elapsed time.

Hmm, but actually, let me reconsider. Let me track the token count as f64, and separately think about the RetryAfter.

You know what, let me just go with f64 and handle the boundary with a careful approach. Let me use the following:

For RetryAfter, I want the smallest integer `ms >= 0` such that `tokens + ms * per_second / 1000 >= n`.

Let me rearrange to avoid division issues. I want smallest `ms` with `ms * per_second >= (n - tokens) * 1000`.

Let `rhs = (n - tokens) * 1000` (f64). I want smallest `ms` with `ms * per_second >= rhs`, i.e., `ms >= rhs / per_second`.

`ms = ceil(rhs / per_second)`.

To compute this robustly, note that `rhs / per_second` — if it's exactly an integer `k`, then `k * per_second == rhs` exactly (in exact arithmetic). In f64, `rhs` and `per_second` are represented, and the division might not be exact.

Ugh, let me just go with a pragmatic approach. Let me compute with f64 and add a tiny epsilon to push values that should be integers up:

Actually no. Let me think about the direction of error.

The token count `T` is computed as `T_prev + gained` where `gained = t * per_second / 1000`. Both `T_prev` and `gained` are f64. The stored `T` has some rounding error `δ` (could be positive or negative).

`needed = n - T = n - T_true - δ`. 

Hmm wait, `T` stored = `T_true + δ`. So `needed = n - T_true - δ = needed_true - δ`.

`exact_ms = needed * 1000 / per_second = (needed_true - δ) * 1000 / per_second = exact_ms_true - δ * 1000 / per_second`.

If `exact_ms_true` is exactly integer `k`, then `exact_ms = k - δ*1000/per_second`. If `δ > 0` (T stored too high), then `exact_ms < k`, ceil gives `k` (correct). If `δ < 0` (T stored too low), then `exact_ms > k`, ceil gives `k+1` (wrong).

So the error direction depends on the sign of `δ`, which is unpredictable.

To be safe, let me round `exact_ms` to the nearest integer if it's within a small epsilon of an integer:

```rust
let exact_ms = needed * 1000.0 / per_second as f64;
let rounded = exact_ms.round();
let ms = if (exact_ms - rounded).abs() < 1e-6 {
    rounded as u64
} else {
    exact_ms.ceil() as u64
};
```

Wait, but this could be wrong too. If true value is `k + 0.0000001` (not an integer, just close), then rounding gives `k`, but correct answer is `k+1`. But `0.0000001` ms is negligible and unlikely to be a real test case. Actually, the true value being `k + 0.0000001` would require `needed * 1000 / per_second = k + 1e-7`, which means `needed = (k + 1e-7) * per_second / 1000`. For this to be a "real" value, `needed` would need to be a specific fraction. Given that tokens are sums of `t * per_second / 1000`, the needed values are also of this form. So `needed * 1000 / per_second` is always a sum of `t_i` values plus acquire amounts... 

Hmm wait. Let me reconsider. `needed = n - T`. `n` is an integer (u64). `T` is a sum of `t_i * per_second / 1000` minus acquired integers. So `T = (integer) * per_second / 1000 - (integer)`. Thus `needed = n - T = n + (integer) - (integer)*per_second/1000`. So `needed * 1000 / per_second = (n + integer)*1000/per_second - integer`. 

This isn't necessarily an integer. E.g., `per_second = 3`, `T = 1 * 3 / 1000 = 0.003`, `n = 1`. `needed = 0.997`. `needed * 1000 / 3 = 997/3 = 332.33...`. So ms = 333. That's fine, not a boundary case.

The boundary case (exact integer) happens when `needed * 1000 / per_second` is an integer. Given the structure, this can happen. E.g., `per_second = 1000`, `T = 2.5` (from `t=2.5`? no, t is integer ms). Hmm, `t` is in ms and is an integer (u64). So `gained = t * per_second / 1000`. With `t` integer and `per_second` integer, `gained = t * per_second / 1000`, which is a rational with denominator dividing 1000.

So `T` is always a rational number with denominator dividing 1000 (times... let me think). `T = sum of (t_i * per_second / 1000) - acquired`. Each `t_i * per_second / 1000` has denominator dividing 1000. So `T = A / 1000` where `A` is an integer (assuming no cap interference, and acquires are integers which are `1000*integer/1000`). Wait, acquires subtract integers, which are `integer * 1000 / 1000`, so still denominator 1000. And the cap sets `T = capacity` which is an integer. So `T = A / 1000` for integer `A` (when not capped), or `T = capacity` (integer) when capped.

So `needed = n - T = (1000n - A) / 1000` (when not capped). Then `needed * 1000 / per_second = (1000n - A) / per_second`. This is an integer iff `per_second | (1000n - A)`.

So the boundary case is when `(1000n - A)` is divisible by `per_second`. In exact arithmetic, this gives an exact integer. In f64, `(1000n - A)/per_second` might have rounding.

Given `A` can be up to `capacity * 1000`, and `capacity` is u64... if capacity is large (like 1e9), then `A` up to 1e12, and `1000n - A` up to 1e15. f64 can represent integers exactly up to 2^53 ≈ 9e15. So for capacity up to ~9e12, `A` is exactly representable. For larger, precision loss.

OK this is getting really deep. Let me step back and make a pragmatic decision.

I'll track tokens as f64. For RetryAfter, I'll compute using f64 with a robust rounding. Given the analysis, the values are rationals with denominator dividing 1000*per_second or so. Let me use a tolerance-based approach.

Actually, let me reconsider using exact integer arithmetic for the token count. 

Idea: Track tokens as f64 for simplicity, but I realize there might be a cleaner way.

Let me reconsider. Actually, let me just track tokens as f64 and compute RetryAfter carefully. For the boundary, I'll use:

```rust
let needed = n as f64 - bucket.tokens;
let ms = (needed * 1000.0 / per_second as f64).ceil();
```

And to handle the boundary, I'll round to a high precision first. Let me think about the precision needed. The values are rationals with denominator dividing `per_second` (after the *1000 cancelation). Actually `needed * 1000 / per_second = (1000n - A)/per_second`. The fractional part is `((1000n - A) mod per_second) / per_second`. If this is 0, it's an exact integer. Otherwise, the fractional part is at least `1/per_second`. So if `per_second <= 1e9`, the fractional part is at least `1e-9`. So a tolerance of `1e-6` would correctly identify exact integers (fractional part 0) vs non-integers (fractional part >= 1e-9)... 

wait, but 1e-9 < 1e-6, so a value with fractional part 1e-9 would be rounded to the nearest integer incorrectly. Hmm. But fractional part 1e-9 means `(1000n - A) mod per_second = 1` (if per_second = 1e9). Then the true ms value is `k + 1e-9`, and the correct answer is `ceil(k + 1e-9) = k+1`. But my rounding would give `k`. Wrong!

But wait, is such a case realistic? `per_second = 1e9`, and `(1000n - A) mod per_second = 1`. This requires specific values. It's possible but edge-casey.

Hmm, let me think about whether to just use exact integer arithmetic.

Let me reconsider. I'll track the token count as f64. Actually, let me track it as an exact value using a different representation.

New idea: Track tokens as f64, but for RetryAfter, reconstruct the exact needed amount.

Actually, the cleanest exact approach: track the token count as a rational `num/den`. But the denominator changes with the cap...

Let me think yet again. Let me track tokens as f64. For RetryAfter, I'll compute using f64 but with a tolerance that adapts.

Actually, let me reconsider the problem constraints. This looks like a Rust exercise, probably with reasonable test values. Let me just use f64 and a reasonable epsilon, and not over-engineer.

Let me use this approach for RetryAfter:
```rust
let needed = n as f64 - bucket.tokens; // > 0
let ms = (needed * 1000.0 / per_second as f64).ceil() as u64;
```

And to handle floating point boundary, I'll check: if the result seems to be an integer plus tiny epsilon, round down. Let me use a relative epsilon.

Hmm, let me think about it more carefully with a concrete robust method.

I want smallest integer `ms` such that `ms * per_second >= needed * 1000` where `needed = n - tokens > 0`.

Let me compute `target = needed * 1000.0` (f64) and `rate = per_second as f64`. I want smallest `ms` with `ms * rate >= target`.

`ms = target / rate`, then ceil. 

To make it robust against the boundary, I can compute `ms_float = target / rate`, then:
- If `ms_float` is very close to an integer `k` (within epsilon), use `k`.
- Else use `ceil(ms_float)`.

The epsilon should be small enough not to swallow real fractional parts but large enough to catch floating point error. Given the analysis, real fractional parts are at least `1/per_second`. If `per_second` is up to, say, 1e6, then fractional parts are at least 1e-6. Floating point error for values up to ~1e6 is about `1e6 * 2^-52 ≈ 2e-10`. So an epsilon of `1e-7` would work: it's larger than FP error (2e-10) but smaller than real fractional parts (1e-6). But if `per_second` is larger (1e9), real fractional parts can be 1e-9, smaller than my epsilon. Conflict.

This is fundamentally hard with f64. Let me just use exact integer arithmetic.

EXACT INTEGER ARITHMETIC APPROACH:

Let me track the token count exactly. Since tokens are rationals with denominator dividing 1000 (as I analyzed), I can track `tokens_milli = tokens * 1000` as... no wait, that's not integer if tokens has denominator 1000. `tokens = A/1000`, so `tokens * 1000 = A`, integer. 

But wait, when capped, `tokens = capacity` (integer), so `tokens * 1000 = capacity * 1000`, integer. And acquires subtract integers, so `tokens * 1000` stays integer. So `tokens_milli = tokens * 1000` is always an integer! Let me track that.

Wait, let me double check. `tokens = A / 1000` where `A` is integer. `tokens_milli = A`. Yes, integer.

But `A` could be large. `A = tokens * 1000 <= capacity * 1000`. If capacity is up to u64 max (~1.8e19), then `A` up to 1.8e22, which overflows u64. Hmm. But capacity is "at least 1" and presumably reasonable. Let me use u128 or f64 for safety. Actually, let me reconsider.

Hmm, but actually the gain is `t * per_second / 1000`. `t` is u64, `per_second` is u64. `t * per_second` could overflow u64. As f64 it's fine. Let me think about using u128.

Actually, let me reconsider. Let me track `tokens` as f64 (simplest) and handle RetryAfter with exact integer arithmetic by reconstructing.

Hmm, but if I track tokens as f64, I've lost the exact value.

Let me track tokens as an exact rational. Let me use the representation: `tokens = numerator / 1000` where numerator is u128 (to avoid overflow). Wait, but is the denominator always exactly 1000? Let me re-examine.

Gain in `t` ms: `t * per_second / 1000`. So the gain in "milli-tokens" (×1000) is `t * per_second`. This is an integer! So if I track tokens in milli-tokens (×1000), each gain adds `t * per_second` (integer), acquires subtract `n * 1000` (integer), and the cap sets it to `capacity * 1000` (integer). So tokens_milli is always an integer. 

So let me track `tokens_milli: u128` (or f64, but let me use exact). Actually, `t * per_second` — `t` up to u64 max, `per_second` up to u64 max, product up to ~3.4e38, which overflows u128 (max ~3.4e38). u128 max is about 3.4e38. Hmm, `t * per_second` where both are u64 max: `(1.8e19)^2 = 3.4e38`, and u128 max is `3.4e38`. So it's right at the boundary. Let me use f64 for the gain computation to avoid overflow, but track tokens_milli as... hmm, if I add f64 to u128, precision loss.

Let me reconsider. Let me just track tokens as f64. For the gain, compute as f64. For RetryAfter, compute with f64 and a robust method. I think for this exercise, f64 is fine. Let me not over-engineer.

Actually, wait. Let me reconsider the precision of tracking tokens as f64 vs the requirement. The requirement says "fractions included (they are kept and add up)". So fractional tokens must be preserved. f64 preserves fractions well (52 bits mantissa). For reasonable values, this is fine.

Let me go with f64 for tokens. For RetryAfter, let me compute robustly.

Let me reconsider the RetryAfter computation once more. I'll compute:

```rust
let needed = n as f64 - bucket.tokens; // > 0, in tokens
// tokens + ms * per_second / 1000

Time is up. Stop thinking and write the final answer now.