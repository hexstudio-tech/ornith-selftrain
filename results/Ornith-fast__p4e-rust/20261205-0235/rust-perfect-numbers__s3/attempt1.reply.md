# Analysis

I need to implement the `classify` function that computes the aliquot sum (sum of proper divisors) and compares it to the number.

Key considerations:
- **`num == 0`** has no valid classification (scheme is for positive integers) → return `None`
- **`num == 1`** is a special case: its only divisor *is itself*, so the aliquot sum is `0`, making it deficient
- For efficiency with large inputs, I use the square-root trick: divisors come in pairs `(d, num/d)`, so I only iterate up to `√num`. I must avoid double-counting when `d == num/d` (perfect squares).

Let me verify a couple cases:
- `6`: sum = 1 + 2 + 3 = 6 → Perfect ✓
- `28`: sum = 1 + 2 + 14 + 4 + 7 = 28 → Perfect ✓
- `12`: sum = 1 + 2 + 6 + 3 + 4 = 16 > 12 → Abundant ✓
- `36` (perfect square): divisor 6 pairs with 6, so it's added only once → sum = 1+2+18+3+12+4+9+6 = 55 > 36 → Abundant ✓

src/lib.rs
```rust
#[derive(Debug, PartialEq, Eq)]
pub enum Classification {
    Abundant,
    Perfect,
    Deficient,
}

pub fn classify(num: u64) -> Option<Classification> {
    if num == 0 {
        return None;
    }

    // The only proper divisor of 1 is... nothing (1 divides itself), so its
    // aliquot sum is 0, making it deficient.
    if num == 1 {
        return Some(Classification::Deficient);
    }

    // Divisors come in pairs (d, num / d), so we only need to scan up to
    // sqrt(num). This keeps the algorithm O(sqrt(num)).
    let mut aliquot_sum: u64 = 1; // 1 is a proper divisor of every num > 1
    let mut divisor: u64 = 2;
    while divisor * divisor <= num {
        if num % divisor == 0 {
            aliquot_sum += divisor;
            let complementary = num / divisor;
            if complementary != divisor {
                aliquot_sum += complementary;
            }
        }
        divisor += 1;
    }

    Some(match aliquot_sum.cmp(&num) {
        std::cmp::Ordering::Equal => Classification::Perfect,
        std::cmp::Ordering::Greater => Classification::Abundant,
        std::cmp::Ordering::Less => Classification::Deficient,
    })
}
```

Cargo.toml requires no changes (no new dependencies needed).