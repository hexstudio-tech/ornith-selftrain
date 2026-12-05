Let me solve this Roman numerals conversion problem in Rust.

The task is to convert numbers from Arabic numerals to Roman numerals. The largest number is 3,999 (MMMCMXCIX).

I need to implement:
1. `Display for Roman` - to return the Roman numeral string representation
2. `From<u32> for Roman` - to construct a Roman object from a number

Let me think about the approach. The standard way is to use a lookup table of value-symbol pairs, sorted from largest to smallest, and greedily subtract.

The pairs are:
- 1000: "M"
- 900: "CM"
- 500: "D"
- 400: "CD"
- 100: "C"
- 90: "XC"
- 50: "L"
- 40: "XL"
- 10: "X"
- 9: "IX"
- 5: "V"
- 4: "IV"
- 1: "I"

Let me implement this.

```rust
use std::fmt::{Display, Formatter, Result};

pub struct Roman(u32);

impl Display for Roman {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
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
        
        write!(f, "{}", result)
    }
}

impl From<u32> for Roman {
    fn from(num: u32) -> Self {
        Roman(num)
    }
}
```

This looks good. Let me verify with a few examples:
- 1 -> "I"
- 4 -> "IV"
- 9 -> "IX"
- 42 -> "XLII" (40 = "XL", 2 = "II")
- 58 -> "LV" (50 = "L", 8 = "VIII")
- 1994 -> "MCMXCIV" (1000 = "M", 900 = "CM", 90 = "XC", 4 = "IV")
- 3999 -> "MMMCMXCIX" (3000 = "MMM", 900 = "CM", 90 = "XC", 9 = "IX")

All good. Let me write out the final files.

The Cargo.toml doesn't need changes since we're not adding dependencies.

Let me finalize.