# Sieve of Eratosthenes Solution

I'll implement the algorithm using a boolean vector to track which numbers are prime, marking off multiples of each prime found.

src/lib.rs
```rust
pub fn primes_up_to(upper_bound: u64) -> Vec<u64> {
    if upper_bound < 2 {
        return Vec::new();
    }

    // is_prime[i] tells whether the number `i` is prime.
    // Index by the number itself, so we need entries for 0..=upper_bound.
    let limit = upper_bound as usize;
    let mut is_prime = vec![true; limit + 1];
    is_prime[0] = false;
    is_prime[1] = false;

    // We only need to sieve up to sqrt(upper_bound); any composite number
    // larger than that has a factor smaller than its square root.
    let mut p: u64 = 2;
    while p * p <= upper_bound {
        if is_prime[p as usize] {
            // Mark all multiples of `p` starting at p*p as not prime.
            // (Starting at p*p is safe: smaller multiples have already
            // been marked by smaller primes.)
            let mut multiple = p * p;
            while multiple <= upper_bound {
                is_prime[multiple as usize] = false;
                multiple += p;
            }
        }
        p += 1;
    }

    (2..=upper_bound)
        .filter(|&i| is_prime[i as usize])
        .collect()
}
```

**How it works:**

1. **Edge case handling** — If `upper_bound < 2`, there are no primes, so we return an empty vector.

2. **Setup** — We create a `vec![true; limit + 1]` where index `i` represents number `i`. Indices 0 and 1 are set to `false` since they aren't prime.

3. **Sieving** — For each candidate prime `p` (up to √upper_bound), if it's still marked prime, we mark every multiple of `p` (starting from `p*p`) as non-prime. Starting at `p*p` is an optimization since smaller multiples were already handled by smaller primes.

4. **Collection** — Finally, we collect all indices that remain marked as prime.

For the example with `upper_bound = 10`, this correctly produces `[2, 3, 5, 7]`.