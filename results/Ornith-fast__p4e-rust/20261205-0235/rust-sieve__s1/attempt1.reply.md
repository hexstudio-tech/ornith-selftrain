# Sieve of Eratosthenes

I'll implement the algorithm using a boolean vector to track which numbers are prime, then mark off multiples of each prime found.

src/lib.rs
```rust
pub fn primes_up_to(upper_bound: u64) -> Vec<u64> {
    if upper_bound < 2 {
        return Vec::new();
    }

    // Index i represents the number i. `true` means "still a candidate prime".
    let mut is_prime = vec![true; (upper_bound + 1) as usize];
    is_prime[0] = false;
    is_prime[1] = false;

    // We only need to sieve up to sqrt(upper_bound). Using division avoids
    // any potential overflow from computing p * p directly.
    let mut p = 2u64;
    while p <= upper_bound / p {
        if is_prime[p as usize] {
            // Mark all multiples of p (starting at p*p) as not prime.
            // Since p * p <= upper_bound here, this multiplication is safe.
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
        .filter(|(_, &candidate)| candidate)
        .map(|(number, _)| number as u64)
        .collect()
}
```

## Explanation

- **Edge case handling:** If `upper_bound < 2`, there are no primes, so we return an empty vector.
- **Sieve setup:** We create a boolean vector `is_prime` of size `upper_bound + 1`, where index `i` corresponds to the number `i`. Everything starts as `true` (a candidate prime), then we explicitly mark `0` and `1` as not prime.
- **Sieving loop:** Starting from `p = 2`, we only need to consider primes up to `√(upper_bound)`. The condition `p <= upper_bound / p` is equivalent to `p * p <= upper_bound` but avoids integer overflow for large inputs.
- **Marking multiples:** For each prime `p`, we mark all its multiples starting from `p * p` as not prime (smaller multiples like `2p`, `3p` were already marked by smaller primes).
- **Collection:** Finally, we collect all indices that remain `true` — those are the primes.

For the example of `upper_bound = 10`, this produces `[2, 3, 5, 7]`.