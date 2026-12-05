# Solution

I'll implement the Sieve of Eratosthenes. The approach:
1. Create a boolean array marking all numbers as "prime" initially.
2. Mark 0 and 1 as not prime.
3. For each prime `p` up to √(upper_bound), mark all its multiples (starting from p²) as not prime.
4. Collect all remaining unmarked numbers.

I use `isqrt()` to compute the limit safely, which guarantees `p*p` never overflows since `p ≤ √(upper_bound)` implies `p*p ≤ upper_bound`.

src/lib.rs
```rust
pub fn primes_up_to(upper_bound: u64) -> Vec<u64> {
    if upper_bound < 2 {
        return Vec::new();
    }

    let size = (upper_bound + 1) as usize;
    let mut is_prime = vec![true; size];
    is_prime[0] = false;
    is_prime[1] = false;

    let limit = upper_bound.isqrt();
    let mut p = 2u64;
    while p <= limit {
        if is_prime[p as usize] {
            let mut multiple = p * p;
            while multiple <= upper_bound {
                is_prime[multiple as usize] = false;
                multiple += p;
            }
        }
        p += 1;
    }

    is_prime
        .iter()
        .enumerate()
        .filter(|(_, &prime)| prime)
        .map(|(i, _)| i as u64)
        .collect()
}
```

Cargo.toml
```toml
[package]
name = "sieve"
version = "0.1.0"
edition = "2024"

# Not all libraries from crates.io are available in Exercism's test runner.
# The full list of available libraries is here:
# https://github.com/exercism/rust-test-runner/blob/main/local-registry/Cargo.toml
[dependencies]
```

**How it works:**
- Numbers `0` and `1` are excluded (not prime by definition).
- We only need to sieve up to `√(upper_bound)` because any composite number `n ≤ upper_bound` must have a factor `≤ √n`.
- Starting each prime's multiples at `p*p` avoids redundant marking (smaller multiples already handled by smaller primes).
- Finally, we collect every index still marked `true`, which gives the primes.