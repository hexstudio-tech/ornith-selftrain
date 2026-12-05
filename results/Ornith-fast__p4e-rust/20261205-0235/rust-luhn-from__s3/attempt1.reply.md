# Analysis

The key insight from the problem's hint ("Perhaps there exists a better solution for this problem?") is that instead of hand-writing `From` for every type (`&str`, `String`, `u8`, `u16`, `u32`, `u64`, `usize`, ...), I can implement a **generic** `From<T>` bound on `Display`. Every string-like and unsigned-integer type implements `Display`, so one blanket impl covers them all.

The `Luhn` struct needs to store its input so `is_valid` can validate it later.

The `is_valid` implementation:
- Iterates digits right-to-left, doubling every second digit (subtracting 9 if > 9).
- Treats spaces as allowed, rejects anything else non-numeric.
- Requires at least 2 digits and a total divisible by 10.

The blanket `impl<T: Display> From<T> for Luhn` is safe under coherence rules because `Luhn` itself doesn't implement `Display`, so it can't overlap with the identity impl `impl<T> From<T> for T`.

src/lib.rs
```rust
use std::fmt::Display;

pub struct Luhn {
    input: String,
}

impl Luhn {
    pub fn is_valid(&self) -> bool {
        let mut sum = 0;
        let mut digit_count = 0;
        let mut double = false;

        for c in self.input.chars().rev() {
            match c.to_digit(10) {
                Some(digit) => {
                    digit_count += 1;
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
                None => {
                    if c != ' ' {
                        return false;
                    }
                }
            }
        }

        digit_count > 1 && sum % 10 == 0
    }
}

impl<T: Display> From<T> for Luhn {
    fn from(input: T) -> Self {
        Luhn {
            input: input.to_string(),
        }
    }
}
```