# Roman Numerals Conversion

I'll implement the standard "greedy" approach: repeatedly subtract the largest possible Roman numeral value and append its symbol. This is both simple and efficient.

The key insight is using a lookup table of value-symbol pairs ordered from largest to smallest, including the subtractive combinations (CM, CD, XC, XL, IX, IV).

src/lib.rs
```rust
use std::fmt::{Display, Formatter, Result};

pub struct Roman(u32);

impl Display for Roman {
    fn fmt(&self, _f: &mut Formatter<'_>) -> Result {
        let mut num = self.0;
        let mut result = String::new();

        let values: [(u32, &str); 13] = [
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

        for (value, symbol) in values {
            while num >= value {
                result.push_str(symbol);
                num -= value;
            }
        }

        _f.write_str(&result)
    }
}

impl From<u32> for Roman {
    fn from(num: u32) -> Self {
        Roman(num)
    }
}
```