## Approach

The hint is the key: implementing the trait by hand for each type fails if a new type appears. The "better solution" is a **blanket implementation** for every type that can be displayed as a string (`T: Display` / `T: ToString`). This covers `&str`, `String`, all integer types, and any future type that implements `Display`.

I implement the Luhn algorithm by:
1. Converting the value to its string form.
2. Reversing chars and skipping spaces.
3. Rejecting any non-digit immediately.
4. Doubling every second digit (subtracting 9 if > 9), summing.
5. Requiring more than one digit and a total divisible by 10.

src/lib.rs
```rust
pub trait Luhn {
    fn valid_luhn(&self) -> bool;
}

/// Blanket implementation: any type that can be displayed as a string
/// automatically gets Luhn validation. This covers `&str`, `String`,
/// and all the integer primitives, and will keep working for new types.
impl<T: std::fmt::Display> Luhn for T {
    fn valid_luhn(&self) -> bool {
        let mut sum = 0;
        let mut count = 0;

        for (i, c) in self
            .to_string()
            .chars()
            .rev()
            .filter(|c| *c != ' ')
            .enumerate()
        {
            match c.to_digit(10) {
                Some(d) => {
                    let mut value = d;
                    if i % 2 == 1 {
                        value *= 2;
                        if value > 9 {
                            value -= 9;
                        }
                    }
                    sum += value;
                    count += 1;
                }
                // Any non-digit character (other than a space) makes it invalid.
                None => return false,
            }
        }

        // A single digit is never a valid Luhn number.
        count > 1 && sum % 10 == 0
    }
}
```

Cargo.toml
```toml
[package]
name = "luhn_trait"
version = "0.1.0"
edition = "2024"

# Not all libraries from crates.io are available in Exercism's test runner.
# The full list of available libraries is here:
# https://github.com/exercism/rust-test-runner/blob/main/local-registry/Cargo.toml
[dependencies]
```

**Notes:**
- I removed the hand-written `impl Luhn for &str` because the blanket `impl<T: Display> Luhn for T` already covers `&str`; keeping both would be a coherence conflict.
- `self` in the trait is `&T`, and `&T: Display` holds whenever `T: Display`, so `self.to_string()` works cleanly for every type.
- Spaces are stripped before processing (allowed anywhere), non-digits fail fast, and the `count > 1` guard rejects single-digit inputs like `"0"`.