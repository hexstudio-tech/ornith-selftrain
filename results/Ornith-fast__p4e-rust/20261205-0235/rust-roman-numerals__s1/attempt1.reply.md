# Roman Numerals Conversion

I'll implement the conversion using a greedy approach with a lookup table of value-symbol pairs, ordered from largest to smallest. For each pair, I repeatedly subtract the value and append the symbol while the number is large enough.

src/lib.rs
```rust
use std::fmt::{Display, Formatter, Result};

pub struct Roman(u32);

impl Display for Roman {
    fn fmt(&self, _f: &mut Formatter<'_>) -> Result {
        let mut num = self.0;
        let mut result = String::new();

        let pairs = [
            (1000, "M"),
            (900, "CM"),
            (500, "D"),
            (400, "CD"),
            (100, "C"),
            (90, "XC"),
            (50, "L"),
            (40, "XL"),
            (10, "X"),
            (9, "IX"),
            (5, "V"),
            (4, "IV"),
            (1, "I"),
        ];

        for &(value, symbol) in &pairs {
            while num >= value {
                result.push_str(symbol);
                num -= value;
            }
        }

        write!(_f, "{}", result)
    }
}

impl From<u32> for Roman {
    fn from(num: u32) -> Self {
        Roman(num)
    }
}
```

Cargo.toml
```toml
[package]
name = "roman_numerals"
version = "0.1.0"
edition = "2024"

# Not all libraries from crates.io are available in Exercism's test runner.
# The full list of available libraries is here:
# https://github.com/exercism/rust-test-runner/blob/main/local-registry/Cargo.toml
[dependencies]
```

**How it works:**

- `Roman` now wraps a `u32` value.
- `From<u32>` simply stores the number.
- `Display` iterates through the value-symbol pairs from largest to smallest. For each pair, it repeatedly appends the symbol and subtracts the value from `num` until `num` is smaller than that value. This naturally handles the subtractive cases (like `IV` for 4, `CM` for 900) because those pairs are included in the table.

For example, `1994` becomes: `M` (1000) → `CM` (900) → `XC` (90) → `IV` (4) = `"MCMXCIV"`.