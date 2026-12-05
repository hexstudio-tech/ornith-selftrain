## Solution

I'll solve this by deriving `b` and `c` algebraically from the two constraints, rather than brute-forcing all combinations.

**Derivation:**
- Given `a + b + c = N` and `a² + b² = c²`
- Substitute `c = N - a - b` into the Pythagorean equation
- After simplification: `b = (N² - 2·N·a) / (2·(N - a))`

This lets us iterate only over `a`, computing `b` (and thus `c`) in O(1), making the whole thing O(N).

I use `u64` for intermediate math to avoid overflow when squaring `N`.

src/lib.rs
```rust
use std::collections::HashSet;

pub fn find(sum: u32) -> HashSet<[u32; 3]> {
    let mut result = HashSet::new();
    let s = sum as u64;

    for a in 1..sum {
        let a = a as u64;
        // Deriving from a + b + c = N and a^2 + b^2 = c^2:
        //   b = (N^2 - 2*N*a) / (2*(N - a))
        let numerator = s * s - 2 * s * a;
        let denominator = 2 * (s - a);

        if numerator % denominator == 0 {
            let b = numerator / denominator;
            let c = s - a - b;

            if a < b && b < c && a * a + b * b == c * c {
                result.insert([a as u32, b as u32, c as u32]);
            }
        }
    }

    result
}
```

**Verification with N = 1000:**
- `a = 200`: `numerator = 1000000 - 400000 = 600000`, `denominator = 2·800 = 1600`, `b = 375`, `c = 425`
- Check: `200 < 375 < 425` ✓ and `200² + 375² = 180625 = 425²` ✓ → `{200, 375, 425}` ✓

The verification `a * a + b * b == c * c` acts as a safety net, though the algebra guarantees correctness whenever `b` divides evenly.