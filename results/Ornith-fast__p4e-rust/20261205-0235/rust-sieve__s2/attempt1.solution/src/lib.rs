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
