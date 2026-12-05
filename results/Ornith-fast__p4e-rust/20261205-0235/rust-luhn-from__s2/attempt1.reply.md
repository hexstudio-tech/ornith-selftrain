## Analysis

The key insight from the hint is that implementing `From` by hand for each type (`&str`, `String`, `u8`, `u64`, etc.) is fragile. A **blanket implementation** using `impl<T: ToString> From<T> for Luhn` covers all convertible types at once, since every unsigned integer, `&str`, and `String` implements `Display` (and therefore `ToString`).

I need to:
1. Give `Luhn` a field to store the validated input.
2. Implement `is_valid` using the Luhn algorithm.
3. Replace the `From<&str>` impl with a blanket `From<T: ToString>` impl.

## Solution

src/lib.rs
```rust
pub struct Luhn {
    input: String,
}

impl Luhn {
    pub fn is_valid(&self) -> bool {
        // Strip spaces before processing.
        let trimmed: String = self
            .input
            .chars()
            .filter(|c| *c != ' ')
            .collect();

        // A valid Luhn number must have at least two digits.
        if trimmed.len() < 2 {
            return false;
        }

        let mut sum = 0;
        let mut double = false;

        // Process from the rightmost digit, doubling every second digit.
        for c in trimmed.chars().rev() {
            match c.to_digit(10) {
                Some(digit) => {
                    let mut value = digit;
                    if double {
                        value *= 2;
                        if value > 9 {
                            value -= 9;
                        }
                    }
                    sum += value;
                    double = !double;
                }
                // Any non-digit character makes the input invalid.
                None => return false,
            }
        }

        sum % 10 == 0
    }
}

// Blanket implementation: any type that can be displayed as a string
// (e.g. &str, String, u8, u16, u32, u64, u128, usize) can be converted.
impl<T: ToString> From<T> for Luhn {
    fn from(input: T) -> Self {
        Luhn {
            input: input.to_string(),
        }
    }
}
```

## Explanation

- **Struct change:** `Luhn` now holds a `String` (`input`) so `is_valid` can validate it later.
- **`is_valid`:**
  - Filters out spaces.
  - Rejects inputs shorter than 2 characters.
  - Iterates over digits right-to-left, doubling every second digit (subtracting 9 if the result exceeds 9, which is equivalent to summing the digits of the product).
  - Returns `false` immediately on any non-digit character.
  - Returns `true` if the total sum is divisible by 10.
- **Blanket `From`:** `impl<T: ToString> From<T> for Luhn` elegantly handles `&str`, `String`, and all unsigned integer types, so the solution won't break if the test suite introduces a new convertible type.