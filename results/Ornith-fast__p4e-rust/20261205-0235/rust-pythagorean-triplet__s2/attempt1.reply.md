# Pythagorean Triplet Solution

## Approach

Given `a + b + c = N` and `a² + b² = c²`, I can derive a formula for `b` in terms of `a`:

Substituting `c = N - a - b` into `a² + b² = c²`:
```
a² + b² = (N - a - b)²
0 = N² - 2Na - 2Nb + 2ab
2b(N - a) = N² - 2Na
b = (N² - 2Na) / (2(N - a))
```

This lets me iterate over `a` only (O(N) instead of O(N²)), checking if `b` comes out to be a positive integer and satisfies `a < b < c`.

## Solution

src/lib.rs
```rust
use std::collections::HashSet;

pub fn find(sum: u32) -> HashSet<[u32; 3]> {
    let mut triplets = HashSet::new();
    let sum = sum as u64;

    for a in 1..=sum / 3 {
        let numerator = sum * sum - 2 * sum * a;
        let denominator = 2 * (sum - a);
        if numerator % denominator == 0 {
            let b = numerator / denominator;
            let c = sum - a - b;
            if a < b && b < c {
                triplets.insert([a as u32, b as u32, c as u32]);
            }
        }
    }

    triplets
}
```

## Explanation

- **Overflow safety**: `sum * sum` can approach `u64::MAX` for the largest `u32` input, so I promote to `u64` for the arithmetic. Since `a ≤ sum/3`, we have `2·sum·a ≤ 2·sum²/3 < sum²`, so `numerator` never underflows.
- **Range of `a`**: Since `a < b < c`, `a` is always the smallest, so `a ≤ sum/3`.
- **Integer check**: `numerator % denominator == 0` ensures `b` is a whole number.
- **Ordering check**: `a < b && b < c` enforces the required strict ordering and guarantees `c` is the largest.

For `N = 1000`, iterating to `a = 200` yields `b = 375` and `c = 425`, giving the single triplet `{200, 375, 425}`.