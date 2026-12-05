Let me solve this Roman numerals conversion task in Rust.

I need to:
1. Implement `Display for Roman` to convert a number to Roman numeral string
2. Implement `From<u32> for Roman` to construct a Roman object from a number

Let me write the implementation.

The standard approach is to use a lookup table of value-symbol pairs, processing from largest to smallest.

```rust
use std::fmt::{Display, Formatter, Result};

pub struct Roman(u32);

impl Display for Roman {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let mut num = self.0;
        let mut result = String::new();
        
        let values = [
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
        
        write!(f, "{}", result)
    }
}

impl From<u32> for Roman {
    fn from(num: u32) -> Self {
        Roman(num)
    }
}
```

This is a clean implementation. Let me verify with some examples:
- 1 = "I"
- 4 = "IV"
- 9 = "IX"
- 42 = "XLII"
- 2018 = "MMXVIII"

For 2018:
- 2018 >= 1000: push "M", num = 1018
- 1018 >= 1000: push "M", num = 18
- 18 < 900... 
- 18 >= 10: push "X", num = 8
- 8 < 9
- 8 >= 5: push "V", num = 3
- 3 >= 1: push "I", num = 2
- 2 >= 1: push "I", num = 1
- 1 >= 1: push "I", num = 0

Result: "MMXVIII" ✓

The implementation looks correct. Let me write out the final files.

I only need to change src/lib.rs. The Cargo.toml doesn't need changes.