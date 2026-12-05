The task is to implement the Sieve of Eratosthenes algorithm in Rust. Let me write the solution.

The function signature is `pub fn primes_up_to(upper_bound: u64) -> Vec<u64>`.

Let me implement the Sieve of Eratosthenes.

I'll use a boolean vector to mark non-primes.

```rust
pub fn primes_up_to(upper_bound: u64) -> Vec<u64> {
    if upper_bound < 2 {
        return Vec::new();
    }
    
    let limit = upper_bound as usize;
    let mut is_prime = vec![true; limit + 1];
    is_prime[0] = false;
    is_prime[1] = false;
    
    let mut p = 2;
    while (p as u64) * (p as u64) <= upper_bound {
        if is_prime[p as usize] {
            let mut multiple = p * p;
            while multiple <= upper_bound {
                is_prime[multiple as usize] = false;
                multiple += p;
            }
        }
        p += 1;
    }
    
    (2..=upper_bound).filter(|&i| is_prime[i as usize]).collect()
}
```

Let me verify this. For upper_bound = 10:
- limit = 10
- is_prime = [false, false, true, true, true, true, true, true, true, true, true] (indices 0-10)
- p = 2, 2*2 = 4 <= 10, is_prime[2] = true, mark 4, 6, 8, 10
- p = 3, 3*3 = 9 <= 10, is_prime[3] = true, mark 9 (6 already marked)
- p = 4, 4*4 = 16 > 10, stop
- filter: 2, 3, 5, 7

That works.

Let me think about edge cases. upper_bound = 0 or 1 returns empty. upper_bound = 2 returns [2].

This looks good. Let me write the final answer.