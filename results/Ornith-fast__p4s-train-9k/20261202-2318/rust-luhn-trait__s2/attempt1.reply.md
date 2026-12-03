## Approach

The starter code implements `Luhn` only for `&str`. The hint ("your solution will fail if a new type is presented. Perhaps there exists a better solution?") points to a **blanket implementation**: implement `Luhn` for *every* type that implements `Display`. All the relevant primitives (`&str`, `String`, `u8`, `u16`, `u32`, `u64`, `usize`, etc.) implement `Display`, so converting `self` to a string and running the Luhn algorithm covers them all.

Here's the Luhn logic:
1. Convert to string and drop spaces.
2. Require at least 2 characters.
3. Reject any non-digit character.
4. From the rightmost digit, double every second digit (subtract 9 if > 9).
5. Accept if the total sum is divisible by 10.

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
            let d = match c.to_ascii_digit() {
                Some(d) => d,
                None => return false,
            };
            let mut digit = d as u32;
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