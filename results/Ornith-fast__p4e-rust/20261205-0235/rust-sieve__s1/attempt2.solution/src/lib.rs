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
        .filter(|(_, candidate)| **candidate)
        .map(|(number, _)| number as u64)
        .collect()
}
