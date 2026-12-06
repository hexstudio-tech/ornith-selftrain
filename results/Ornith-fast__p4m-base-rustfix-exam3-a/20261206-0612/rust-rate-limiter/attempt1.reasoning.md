Let me analyze this task carefully.

I need to implement a token-bucket rate limiter in Rust. Let me understand the requirements:

1. **Clock trait**: Provides `now_ms() -> u64`.

2. **Limiter::new(clock, capacity, per_second)**: 
   - Takes any `C: Clock`
   - `capacity`: size of bucket in tokens (u64, at least 1)
   - `per_second`: tokens gained per second (u64, at least 1)

3. **Bucket behavior**:
   - New key starts full
   - Tokens grow continuously: in `t` ms, bucket gains `t * per_second / 1000` tokens (with fractions kept)
   - Never more than `capacity`
   - If clock goes back, no time has passed

4. **`.try_acquire(key, n)`**:
   - `Ok(())` if bucket has at least `n` tokens; take them away
   - `Err(Denied::TooMany)` if `n > capacity`, without touching bucket
   - otherwise `Err(Denied::RetryAfter(ms))`: smallest whole ms after which bucket will have `n` tokens. Nothing taken.

5. **`.tokens(key)`**: whole tokens bucket has now (`capacity` for unseen key). Does NOT create bucket.

6. **`.buckets()`**: number of keys seen so far

7. **`.forget_full()`**: drops buckets that are full now (so their keys count as new again)

Let me think about the data structures.

I'll use a `HashMap<K, f64>` to store the fractional tokens for each key. But wait, the key type isn't specified. Let me look at the signature again.

`Limiter::new(clock, capacity, per_second)` - but the struct only has `clock: C`. So I need to add fields for capacity, per_second, and the buckets map.

The key type needs to be generic. Let me use `K: Eq + Hash`.

Let me think about the token representation. I'll store tokens as `f64` to keep fractions. But f64 might have precision issues. Let me think...

Actually, let me think about precision. The tokens grow by `t * per_second / 1000`. If I use f64, there could be precision issues but it's probably fine for this task. Alternatively, I could use integer arithmetic with a fixed-point representation.

Let me think about using f64 first, then consider integer arithmetic.

Actually, let me reconsider. The problem says "fractions included (they are kept and add up)". So I need to track fractional tokens. f64 is a natural choice.

But there might be precision concerns in tests. Let me think about what's cleanest.

Let me use f64 for the token storage.

Let me define:
```rust
use std::collections::HashMap;
use std::hash::Hash;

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
    capacity: f64,
    per_second: f64,
    buckets: HashMap<String, f64>,  // or generic K
}
```

Hmm, but the key type. Let me make it generic:

```rust
pub struct Limiter<C, K = String> {
    ...
}
```

Wait, but the task says `Limiter::new(clock, capacity, per_second)`. The generic parameter K isn't mentioned. Let me think about whether to make K generic with a default or not.

Actually, since the tests aren't shown, I should make it flexible. Let me make K generic with a default of String. Actually, let me think about what's most natural.

Hmm, let me reconsider. The signature in the task is `Limiter::new(clock, capacity, per_second)`. It doesn't mention the key type in new. So the key type is probably a generic on the struct.

Let me make it:
```rust
pub struct Limiter<C, K = String> {
    clock: C,
    capacity: f64,
    per_second: f64,
    buckets: HashMap<K, f64>,
}
```

And:
```rust
impl<C, K> Limiter<C, K>
where
    C: Clock,
    K: Eq + Hash,
{
    pub fn new(clock: C, capacity: u64, per_second: u64) -> Self {
        Limiter {
            clock,
            capacity: capacity as f64,
            per_second: per_second as f64,
            buckets: HashMap::new(),
        }
    }
    
    pub fn try_acquire(&mut self, key: K, n: u64) -> Result<(), Denied> {
        ...
    }
    
    pub fn tokens(&self, key: &K) -> u64 {
        ...
    }
    
    pub fn buckets(&self) -> usize {
        self.buckets.len()
    }
    
    pub fn forget_full(&mut self) {
        ...
    }
}
```

Wait, but `.tokens(key)` takes a key. Is it `&K` or `K`? Let me think. It says "It does not create the bucket." So it takes a key reference probably. Let me use `&K`.

Hmm, but actually let me reconsider the precision issue more carefully.

Let me think about the token growth calculation. In `t` ms, gain `t * per_second / 1000` tokens. With f64, this is `t as f64 * per_second / 1000.0`.

For `.tokens(key)`, I need to compute the current tokens: `stored + elapsed_ms * per_second / 1000`, capped at capacity, then take the floor (whole tokens).

For `.try_acquire`, similar but I need to check if >= n.

For `RetryAfter`, I need to find the smallest whole ms after which the bucket will have n tokens.

Let me think about `RetryAfter`. Currently the bucket has `current` tokens (fractional). To have `n` tokens, I need `current + elapsed * per_second / 1000 >= n`. So `elapsed >= (n - current) * 1000 / per_second`. The smallest whole ms is `ceil((n - current) * 1000 / per_second)`.

Wait, but I need to be careful. "the smallest whole number of milliseconds after which the bucket will have n tokens". So after `ms` milliseconds, tokens = `current + ms * per_second / 1000`. I need this `>= n`. So `ms >= (n - current) * 1000 / per_second`. Smallest whole ms is `ceil((n - current) * 1000 / per_second)`.

But there's a subtlety with the clock. The clock only gives integer ms. So at time `now_ms + ms`, the elapsed is `ms`, and tokens = `current + ms * per_second / 1000`.

Hmm wait, but actually the way the bucket works, tokens are stored as a continuous value. When we access at a later time, we add `elapsed * per_second / 1000`. So at time `t2 = t1 + ms`, tokens = `current_tokens_at_t1 + ms * per_second / 1000`.

So RetryAfter = `ceil((n - current) * 1000 / per_second)`.

But wait, what if `current >= n` already? Then it wouldn't be Denied::RetryAfter, it would be Ok. So in RetryAfter, we know `current < n`, so `n - current > 0`.

Let me also handle the case where the clock is integer. Since now_ms returns u64, elapsed is always a non-negative integer. So ms is an integer.

Let me compute `ceil((n - current) * 1000 / per_second)`.

Using f64: `(n - current) * 1000.0 / per_second`, then `ceil`.

Hmm, but there might be precision issues with ceil. Let me think about using integer arithmetic to be safe.

Actually, let me reconsider using integer arithmetic throughout. 

The token growth per ms is `per_second / 1000` tokens. This is a fraction. To keep exact fractions, I could store tokens in units of `1/1000` of a token, or use some other fixed point.

Wait, `t * per_second / 1000`. If I store tokens in milli-tokens (units of 1/1000 token), then growth in `t` ms is `t * per_second` milli-tokens. That's exact integer arithmetic!

Let me define capacity in milli-tokens: `capacity * 1000`. And store `tokens_milli: u64` but it can be less than capacity*1000... no wait, tokens can be fractional but always between 0 and capacity. In milli-tokens, between 0 and capacity*1000.

But the issue: when tokens grow, they accumulate. Let me store `tokens_milli: u64` where the actual token count is `tokens_milli / 1000`.

Wait, but can tokens_milli overflow? capacity is u64, could be large. capacity * 1000 could overflow u64 if capacity > u64::MAX / 1000. That's unlikely in practice but possible. Let me use u128 or f64 to be safe. Hmm.

Actually, let me reconsider. Let me use f64 for simplicity but be careful with the ceil computation.

Actually, let me think about whether integer arithmetic with u128 is cleaner and avoids precision issues.

Let me use milli-tokens as u128 to avoid overflow:
- `capacity_milli: u128 = capacity as u128 * 1000`
- `per_second: u128 = per_second as u128`
- `tokens_milli: u128` stored per bucket

Growth in `t` ms: `t * per_second` milli-tokens.

Current tokens at time `t2` given stored at `t1`: `min(capacity_milli, stored + (t2 - t1) * per_second)`.

`.tokens(key)`: `(current_milli / 1000) as u64` (floor).

`.try_acquire(key, n)`:
- if `n > capacity`: TooMany
- compute `current_milli`. If `current_milli >= n * 1000`: Ok, subtract `n * 1000`.
- else: RetryAfter. Need smallest ms such that `current_milli + ms * per_second >= n * 1000`. So `ms >= (n * 1000 - current_milli) / per_second`. `ms = ceil((n * 1000 - current_milli) / per_second)`.

`ceil(a / b)` for positive integers = `(a + b - 1) / b`.

So `ms = (n * 1000 - current_milli + per_second - 1) / per_second`.

Wait, but I need to double check. We need `current_milli + ms * per_second >= n * 1000`. So `ms * per_second >= n * 1000 - current_milli`. Let `diff = n * 1000 - current_milli > 0`. Then `ms >= diff / per_second`. Smallest integer ms = `ceil(diff / per_second) = (diff + per_second - 1) / per_second`.

Yes.

`.forget_full()`: drop buckets where `current_milli == capacity_milli` (full). Actually, "full now" means after computing current tokens, the bucket is at capacity. Since tokens are capped at capacity, a bucket is full when `current_milli >= capacity_milli`, i.e., `== capacity_milli`.

Wait, but should I update the stored value before checking? The stored value could be less than capacity but current (with growth) equals capacity. Let me compute current and check.

Actually, let me reconsider. A bucket is "full now" if its current token count == capacity. Current = `min(capacity_milli, stored + growth)`. So full iff `stored + growth >= capacity_milli`.

Let me now think about the key type and method signatures more.

The methods:
- `try_acquire(&mut self, key: K, n: u64) -> Result<(), Denied>` — takes ownership of key? Or `&K`? Let me think. Since we store the key in the HashMap, and we need to look it up, we can take `&K` and clone, or take `K` by value. Taking `K` by value is cleaner. But then we can't reuse the key. Hmm. Let me use `&K` to be flexible, or `K`. 

Actually, the task doesn't specify. Let me think about what's most idiomatic and likely expected. Since it's a rate limiter, keys are often strings or small values. Let me use `K` by value for try_acquire (we need to insert it anyway), and `&K` for tokens (read-only, doesn't create).

Hmm, but for consistency... Let me think. Actually, let me reconsider.

Let me look at `.tokens(key)` — "It does not create the bucket." So it takes a key and returns tokens without creating. This suggests `&K` (borrow) since it doesn't need ownership.

For `.try_acquire(key, n)`, we need to potentially insert the key, so `K` by value makes sense, or `&K` with clone.

Let me go with:
- `try_acquire(&mut self, key: K, n: u64)`
- `tokens(&self, key: &K) -> u64`
- `buckets(&self) -> usize`
- `forget_full(&mut self)`

Hmm, wait. But actually there's ambiguity. Let me reconsider making it more flexible. 

Actually, I realize I should think about what the test harness might expect. Since I don't have the tests, let me make reasonable choices and make the API as natural as possible.

Let me reconsider: maybe keys should be `&K` everywhere to avoid ownership issues, but then for try_acquire I'd need `K: Clone`. That's a reasonable constraint. Or take `K` by value.

I'll go with taking `K` by value for try_acquire and `&K` for tokens. This is clean.

Wait, actually, let me reconsider once more. Let me reconsider whether to make the key type generic at all, or just use String. The task says "one bucket per key" but doesn't specify the key type. Given the struct is generic over C (Clock), it's natural to also make it generic over K (Key). Let me make it generic with a default.

Actually, let me reconsider. If I make it generic over K with a default `K = String`, then `Limiter<C>` works and `Limiter<C, MyKey>` also works. That's flexible.

But wait, there's a subtlety with the `impl` block. Let me write:

```rust
impl<C, K> Limiter<C, K>
where
    C: Clock,
    K: Eq + Hash + Clone,
{
    ...
}
```

Hmm, do I need Clone? If try_acquire takes K by value, no. If tokens takes &K, no. Let me not require Clone unless needed.

Actually, wait. Let me reconsider `try_acquire`. If I take `K` by value and it's a lookup + insert, that's fine. Let me do that.

Let me now also reconsider: the `new` function signature. `Limiter::new(clock, capacity, per_second)`. capacity and per_second are u64. Good.

Let me also think: should capacity and per_second be stored as u64 or f64/u128? I'll store them as needed for computation. Let me store `capacity` as u64 and `per_second` as u64, and convert when needed. Or store derived values. Let me store the raw u64 values and convert in methods. Actually, storing as u128 derived values is convenient. Let me store `capacity_milli` and `per_second` as u128. But then I lose the original... I don't need the original. Let me just store what I need.

Hmm, but for clarity, let me store capacity and per_second as u64 and compute milli-tokens on the fly. Actually, storing per_second as u128 and capacity_milli as u128 avoids repeated conversions. Let me store:
- `per_second: u128`
- `capacity_milli: u128`

Wait, but I also might want capacity for... no. Let me just store these.

Hmm, actually, let me reconsider using f64 vs integer. The problem is precision in tests. Let me think about what tests might check.

Test scenario: capacity=10, per_second=1000 (1 token per ms). Start full with 10 tokens. try_acquire(1). Now 9 tokens. Wait 1 ms. Now 10 tokens again.

With integer milli-tokens: capacity_milli = 10000. per_second = 1000. Start: 10000 milli-tokens = 10 tokens. try_acquire(1): subtract 1000. Now 9000. After 1 ms: 9000 + 1*1000 = 10000. Good, 10 tokens.

RetryAfter: suppose 9 tokens (9000 milli), want 10 tokens (10000 milli). diff = 1000. per_second = 1000. ms = (1000 + 1000 - 1)/1000 = 1999/1000 = 1. So 1 ms. After 1 ms, 9000 + 1000 = 10000 = 10 tokens. Correct, smallest ms is 1.

Another: capacity=1, per_second=1. 1 token per second. Start full (1 token). try_acquire(1): 0 tokens. Want 1 token. diff = 1000 milli. per_second = 1. ms = (1000 + 1 - 1)/1 = 1000. So 1000 ms = 1 second. Correct.

Let me think about a fractional case. capacity=10, per_second=1. 1 token per second = 1 milli-token per ms. Start full: 10000 milli = 10 tokens. try_acquire(10): 0 tokens. Now try_acquire(1) immediately: 0 < 1000, so RetryAfter. diff = 1000. per_second = 1. ms = 1000. Correct, need 1 second to get 1 token.

Now a trickier fractional case. per_second such that growth is fractional. capacity=10, per_second=3. Growth per ms = 3 milli-tokens = 0.003 tokens. Start full: 10000. try_acquire(10): 0. Now tokens = 0. Wait 333 ms: 333*3 = 999 milli = 0.999 tokens. Whole tokens = 0. Wait 334 ms: 334*3 = 1002 milli = 1.002 tokens. Whole = 1. So after 333 ms, 0 whole tokens; after 334 ms, 1 whole token. 

RetryAfter for n=1: diff = 1000 - 0 = 1000. per_second = 3. ms = (1000 + 3 - 1)/3 = 1002/3 = 334. So 334 ms. Correct!

Let me verify: at 334 ms, tokens = 999... wait let me recompute. Start at 0 milli-tokens. After t ms: t*3 milli-tokens. Want >= 1000 milli-tokens (1 token). t*3 >= 1000. t >= 333.33. Smallest integer t = 334. Correct.

Great, integer arithmetic with milli-tokens works cleanly and avoids precision issues.

But wait, I need to double-check the "current tokens" computation when clock goes back. "If the clock goes back, no time has passed." So elapsed = max(0, t2 - t1). Since these are u64, I compute `t2.saturating_sub(t1)`.

Now, one concern: when I update a bucket, I store the new token value (after growth and after acquisition). But I also need to remember the time for future growth. So I need to store both `tokens_milli` and `last_time_ms`.

Let me store `HashMap<K, (u128, u64)>` where the tuple is `(tokens_milli, last_time_ms)`.

Wait, but `.tokens(key)` doesn't create the bucket. So for tokens, I look up; if not present, return capacity. If present, compute current = min(capacity, stored + elapsed * per_second), return current / 1000. This doesn't modify the map, so no creation. Good. But should I update the stored time? No, because it doesn't create the bucket and shouldn't have side effects... Actually, updating stored time without creating would be weird. Let me not modify in tokens.

Hmm, but actually there's a subtle issue. If I don't update the stored tokens/time in `tokens`, that's fine because the stored value is always the value at `last_time`. Future accesses recompute growth. So `tokens` is purely read-only. Good.

For `try_acquire`, I look up (or create if absent, starting full), compute current, then process.

Wait, "A bucket for a new key starts full." So when try_acquire is first called with a key, the bucket starts full. So I create it with tokens_milli = capacity_milli, last_time = now.

Let me reconsider: when I look up a key in try_acquire and it's absent, I create it as full. Then compute current (which is full), then try to acquire n.

Let me write try_acquire:

```rust
pub fn try_acquire(&mut self, key: K, n: u64) -> Result<(), Denied> {
    if n > self.capacity {
        return Err(Denied::TooMany);
    }
    let now = self.clock.now_ms();
    // get or create
    let entry = self.buckets.entry(key).or_insert_with(|| (self.capacity_milli, now));
    // compute current tokens
    let stored = entry.0;
    let last = entry.1;
    let elapsed = now.saturating_sub(last);
    let current = (stored + elapsed as u128 * self.per_second).min(self.capacity_milli);
    // check if enough
    let need = n as u128 * 1000;
    if current >= need {
        entry.0 = current - need;
        entry.1 = now;
        Ok(())
    } else {
        // RetryAfter
        let diff = need - current;
        let ms = (diff + self.per_second - 1) / self.per_second;
        // don't modify? or update time?
        // "Nothing is taken." But should we update last_time? 
        // Hmm. If we don't update, next access recomputes growth from last_time, which is fine.
        // But we could update to now to avoid recomputation. Either works.
        // Let me not modify to keep it simple, but actually updating is fine and avoids the value growing unboundedly... no it's capped.
        // Actually, let me update last_time to now to normalize. But then stored stays current. Let me do it for cleanliness.
        // Actually, simpler to not touch. Let me not touch.
        Err(Denied::RetryAfter(ms as u64))
    }
}
```

Wait, but there's a subtlety. When I create the bucket with `or_insert_with`, the stored time is `now`. But what if the clock is used to compute... no, that's fine.

Hmm, but actually, there's a subtle issue with `or_insert_with` and the `now` value. When the key is new, we set last_time = now and tokens = capacity_milli. Good.

But wait, what about the `entry` borrow issue. I borrow `self.buckets` mutably via entry, and also access `self.capacity`, `self.capacity_milli`, `self.per_second`, `self.clock`. Since those are immutable borrows of self while self.buckets is mutably borrowed... in Rust, this is a problem because `entry` borrows all of `self.buckets` but not the whole self. Actually, `self.buckets.entry(key)` borrows `self.buckets` mutably, which is a field. Accessing `self.capacity` etc. borrows other fields immutably. Field-level borrow checking allows this (disjoint borrows). But `self.clock.now_ms()` — clock is another field. Should be fine with disjoint borrows.

But `now` is computed before the entry. Let me compute `now` first, then do the entry. Good, I did that.

Actually wait, there's an issue: I compute `now` before entry, then `or_insert_with(|| (self.capacity_milli, now))`. The closure captures `self.capacity_milli` and `now`. But `self.capacity_milli` — inside the closure, I'm referencing self.capacity_milli while also having a mutable borrow of self.buckets (the entry). Hmm, the closure is passed to or_insert_with. When is it called? If the key exists, it's not called. If not, it's called. The closure captures `&self.capacity_milli` (immutable) and `now` (Copy). But we're inside a method where `self` is mutably borrowed for the entry. This might cause a borrow conflict.

Let me restructure to avoid this. Let me extract capacity_milli into a local variable before, or handle creation separately.

```rust
pub fn try_acquire(&mut self, key: K, n: u64) -> Result<(), Denied> {
    if n > self.capacity {
        return Err(Denied::TooMany);
    }
    let now = self.clock.now_ms();
    let capacity_milli = self.capacity_milli;
    let per_second = self.per_second;
    let entry = self.buckets.entry(key).or_insert_with(|| (capacity_milli, now));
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
```

This should work with disjoint borrows since I extracted the values.

Wait, but `entry` borrows `self.buckets` mutably, and I use `capacity_milli`, `per_second`, `now` which are locals. Good. And `entry.0`, `entry.1` are accessed. Good.

Now for `tokens`:

```rust
pub fn tokens(&self, key: &K) -> u64 {
    match self.buckets.get(key) {
        Some((stored, last)) => {
            let now = self.clock.now_ms();
            let elapsed = now.saturating_sub(*last);
            let current = (*stored + elapsed as u128 * self.per_second).min(self.capacity_milli);
            (current / 1000) as u64
        }
        None => self.capacity,
    }
}
```

Wait, `tokens` returns `capacity` for unseen key. capacity is u64. But current/1000 in milli-tokens: current is in milli-tokens, so current/1000 is whole tokens. For unseen, return self.capacity (u64). Good.

Hmm, but should tokens be capped? For unseen, it's capacity. For seen, it's min(capacity, stored+growth)/1000. Good.

Now `buckets`:
```rust
pub fn buckets(&self) -> usize {
    self.buckets.len()
}
```

Now `forget_full`:
```rust
pub fn forget_full(&mut self) {
    let now = self.clock.now_ms();
    self.buckets.retain(|_, (stored, last)| {
        let elapsed = now.saturating_sub(*last);
        let current = (*stored + elapsed as u128 * self.per_second).min(self.capacity_milli);
        current != self.capacity_milli
    });
}
```

Wait, "drops the buckets that are full now". So keep buckets that are NOT full. `retain` keeps entries where predicate is true. So predicate = "not full" = `current != capacity_milli`. Good.

But hold on, do I need to update the stored values for the kept buckets? No, because retain doesn't remove them, and future accesses recompute growth. But there's a subtle issue: the `last` time for kept buckets stays the same, which is correct (we didn't access them, so no growth recorded yet). Good.

Hmm wait, but actually, should forget_full also normalize? No. It just drops full buckets. Kept buckets retain their stored state. Good.

Now, let me reconsider the data types. I used u128 for milli-tokens. capacity is u64, so capacity_milli = capacity as u128 * 1000. Max capacity is u64::MAX ~ 1.8e19, times 1000 = 1.8e22, which fits in u128 (max ~3.4e38). Good. elapsed * per_second: elapsed is u64 (max ~1.8e19), per_second is u64. Product could be up to 3.24e38, which fits in u128. But elapsed is time in ms, realistically small. Still, u128 is safe.

Actually wait, `elapsed as u128 * per_second` — per_second is u128 (I stored it as u128). elapsed as u128. Product fits in u128. Good.

Let me reconsider storing per_second. I'll store `per_second: u128`. And capacity_milli: u128.

Actually, let me reconsider whether to store capacity as u64 too, for the `n > self.capacity` check and for `tokens` returning capacity. Yes, store capacity as u64.

Let me finalize the struct:
```rust
pub struct Limiter<C, K = String> {
    clock: C,
    capacity: u64,
    capacity_milli: u128,
    per_second: u128,
    buckets: HashMap<K, (u128, u64)>,
}
```

Hmm, wait. Let me reconsider the default type parameter. If I add `K = String`, then `Limiter<C>` defaults K to String. But the original struct was `Limiter<C>`. Adding a default is fine and backward compatible. But if the tests use `Limiter<C, MyKey>`, that also works. If tests use `Limiter<C, String>`, works. Good.

But actually, do I even need K to be generic? The task doesn't specify. Let me make it generic with default String to be safe. Actually, let me reconsider — maybe simpler to just use String. But generic is more flexible and matches "one bucket per key" generality. Let me go generic with default.

Hmm, wait. Let me reconsider. If I make it generic over K, then the `impl` needs `K: Eq + Hash`. And methods take `K` or `&K`. Let me think about whether the test might call `limiter.try_acquire("mykey", 1)` with a string literal. A string literal `&str`. If try_acquire takes `K = String`, then I'd need to pass `String`, not `&str`. Hmm. That could be an issue.

Let me reconsider. If the test does `limiter.try_acquire("foo", 1)` where "foo" is `&str`, and K = String, it won't compile. But if K = &str, then... hmm.

This is getting complicated. Let me think about what's most likely.

Actually, maybe I should make the key parameter generic in the method signature too, so it works with any type that converts. Like:

```rust
pub fn try_acquire<Q>(&mut self, key: Q, n: u64) -> Result<(), Denied>
where Q: Into<K> ... 
```

Hmm, that's overcomplicating.

Let me step back. The task is somewhat ambiguous about the key type. Let me make reasonable choices:
- Make Limiter generic over K with default String.
- try_acquire takes `key: K` (by value).
- tokens takes `key: &K`.

But to handle string literals nicely, maybe I should think differently.

Actually, you know what, let me reconsider. Perhaps the cleanest is to not make it generic over K at all, and just use a concrete key type. But what type? The task says "one bucket per key" generically. 

Hmm, let me look at the struct definition again:
```rust
pub struct Limiter<C> {
    clock: C,
}
```

It's generic only over C. So maybe the key is meant to be a concrete type, or maybe I should add K. 

Given the ambiguity, let me make it generic over K with a default, and use `K` by value for try_acquire. If tests pass String or &str, I might need to adjust. But I can't see the tests.

Wait, let me reconsider. Actually, maybe the safest bet given typical Rust rate limiter designs and the task description is to make it generic over both C and K, with K defaulting to String. Let me go with that.

Actually, let me reconsider the whole thing. Let me re-read the task.

"Implement a token-bucket rate limiter, one bucket per key, that reads the time from a clock given by the user."

"`Limiter::new(clock, capacity, per_second)` takes any `C: Clock`..."

So new takes (clock, capacity, per_second). The clock is C. The key type isn't mentioned in new. So keys are probably a generic parameter of the struct.

Let me go with generic over K, default String.

Let me reconsider the method signatures once more, thinking about test ergonomics:

For `try_acquire`, taking `K` by value means the caller must own the key. For a String key, that means moving the String. For &str... would need K = &str. 

Alternatively, take `&K` and require K: Clone. Then `limiter.try_acquire(&"foo".to_string(), 1)` or with K = String, `limiter.try_acquire(&my_string, 1)`.

Hmm. I think taking K by value is cleaner and more common. Let me go with that. For tests using string literals, they'd do `limiter.try_acquire("foo".to_string(), 1)` or the default K might be something else.

Ugh, I really can't know without tests. Let me make the most standard choice.

Actually, let me reconsider. Let me make it generic over K with default, take K by value for try_acquire, and &K for tokens. This is the most idiomatic. Let me go.

Wait, actually, I want to reconsider whether tokens should take K or &K. Since it doesn't create the bucket and just reads, &K makes sense (borrow). Let me use &K.

Hmm, but for consistency, maybe both should take the same. Let me think... try_acquire needs to insert, so it needs the key to own or clone. tokens just reads, so &K. Different signatures are fine.

Let me also double check: does `try_acquire` with K by value work if the key doesn't need to be kept? We insert it into the map, so we need ownership. Good.

Let me also reconsider: what if the same key is acquired twice? First call creates bucket. Second call finds it. Good.

Now let me reconsider the "new key starts full" for tokens and try_acquire. For tokens, unseen key returns capacity (full). For try_acquire, unseen key creates with full. Good. Consistent.

Let me now also reconsider: in try_acquire, when creating a new bucket, I set last_time = now. But what if the clock returns 0 for the first call? Then last = 0. Next call at now=5, elapsed = 5. Fine.

Edge: clock goes back. E.g., first call now=100, last=100. Second call now=50. elapsed = 50.saturating_sub(100) = 0. So no growth. Good.

Now, let me reconsider the RetryAfter computation once more for correctness with the "smallest whole ms" semantics.

We have current tokens (milli) = `current`. We want n tokens = `n*1000` milli. Currently `current < n*1000`. After `ms` ms, tokens = `current + ms * per_second` milli (capped at capacity, but since n <= capacity, and current < n*1000 <= capacity*1000, the growth to reach n*1000 won't exceed capacity... wait, could it? current + ms*per_second where ms is chosen so this equals n*1000 (or just above). n*1000 <= capacity*1000 since n <= capacity. So it won't exceed capacity. Good, no capping issue for RetryAfter.)

Wait, is n <= capacity guaranteed in RetryAfter? We return TooMany if n > capacity. So in RetryAfter, n <= capacity. So n*1000 <= capacity*1000. And we compute ms to reach n*1000, which is <= capacity. So no capping. Good.

ms = ceil((n*1000 - current) / per_second) = (diff + per_second - 1) / per_second where diff = n*1000 - current > 0.

Let me double check with integer division. `diff` and `per_second` are u128 positive. `(diff + per_second - 1) / per_second` is the standard ceil. Good.

Now, one concern: `ms as u64`. Could ms exceed u64? diff <= capacity*1000 <= u64::MAX * 1000. per_second >= 1. ms = diff/per_second roughly <= capacity*1000. capacity <= u64::MAX. capacity*1000 could exceed u64::MAX. Hmm. So ms as u64 could overflow if capacity is huge. But realistically capacity is small. Let me not worry, but I could use saturating cast or just as u64. Actually, if it overflows in debug mode, panic. Let me use `.saturating_cast()` to be safe? Or just assume reasonable values. The

Time is up. Stop thinking and write the final answer now.