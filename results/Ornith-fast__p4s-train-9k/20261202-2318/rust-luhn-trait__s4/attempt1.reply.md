# Luhn: Using a Custom Trait

The hint points toward using a **macro** to implement the trait generically for all the primitive integer types, rather than writing out a manual `impl` for each one. This way, if a new type is presented, it still works. I'll factor the actual algorithm into a single helper function operating on a string, then delegate every type to it.

src/lib.rs
```rust
pub trait Luhn {
    fn valid_luhn(&self) -> bool;
}

/// Core Luhn validation, applied to a string of digits (spaces already
/// filtered out by callers). Returns `false` for strings of length <= 1
/// or that contain any non-digit characters.
fn luhn_check(digits: &str) -> bool {
    let cleaned: String = digits.chars().filter(|c| *c != ' ').collect();

    if cleaned.len() <= 1 || !cleaned.chars().all(|c| c.is_ascii_digit()) {
        return false;
    }

    let sum: u32 = cleaned
        .chars()
        .rev()
        .enumerate()
        .map(|(i, c)| {
            let mut d = c.to_digit(10).unwrap();
            // Double every second digit, counting from the right.
            if i % 2 == 1 {
                d *= 2;
                if d > 9 {
                    d -= 9;
                }
            }
            d
        })
        .sum();

    sum % 10 == 0
}

impl Luhn for &str {
    fn valid_luhn(&self) -> bool {
        luhn_check(self)
    }
}

impl Luhn for String {
    fn valid_luhn(&self) -> bool {
        luhn_check(self)
    }
}

/// Implement `Luhn` for every integer type by converting to a string and
/// delegating to the shared helper. A macro keeps this DRY and means new
/// types can be added without touching this file.
macro_rules! impl_luhn_for_int {
    ($($ty:ty),* $(,)?) => {
        $(
            impl Luhn for $ty {
                fn valid_luhn(&self) -> bool {
                    luhn_check(&self.to_string())
                }
            }
        )*
    };
}

impl_luhn_for_int!(u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize);
```