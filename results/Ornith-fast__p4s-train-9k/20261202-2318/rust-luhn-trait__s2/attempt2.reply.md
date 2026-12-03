The error is because the method is `to_digit(10)`, not `to_ascii_digit()`. Let me fix that.

src/lib.rs
```rust
use std::fmt::Display;

pub trait Luhn {
    fn valid_luhn(&self) -> bool;
}

impl<T: Display> Luhn for T {
    fn valid_luhn(&self) -> bool {
        let chars: Vec<char> = self
            .to_string()
            .chars()
            .filter(|&c| c != ' ')
            .collect();

        if chars.len() < 2 {
            return false;
        }

        let mut sum = 0;
        for (i, c) in chars.iter().rev().enumerate() {
            let digit = match c.to_digit(10) {
                Some(d) => d,
                None => return false,
            };
            let mut digit = digit;
            if i % 2 == 1 {
                digit *= 2;
                if digit > 9 {
                    digit -= 9;
                }
            }
            sum += digit;
        }

        sum % 10 == 0
    }
}
```