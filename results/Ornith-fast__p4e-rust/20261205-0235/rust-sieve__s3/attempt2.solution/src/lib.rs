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
        .filter(|&(_, prime)| prime)
        .map(|(i, _)| i as u64)
        .collect()
}
