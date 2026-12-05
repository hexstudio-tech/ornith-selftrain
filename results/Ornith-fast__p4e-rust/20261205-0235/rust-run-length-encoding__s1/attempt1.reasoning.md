Let me implement run-length encoding and decoding in Rust.

For `encode`:
- Iterate through the source string
- Count consecutive identical characters
- When the character changes, append the count (if > 1) and the character

For `decode`:
- Iterate through the encoded string
- Parse numbers (count)
- When we hit a non-digit character, repeat it count times (default 1 if no number)

Let me write the code.

```rust
pub fn encode(source: &str) -> String {
    let mut result = String::new();
    let chars: Vec<char> = source.chars().collect();
    let mut i = 0;
    
    while i < chars.len() {
        let current = chars[i];
        let mut count = 1;
        
        while i + 1 < chars.len() && chars[i + 1] == current {
            count += 1;
            i += 1;
        }
        
        if count > 1 {
            result.push_str(&count.to_string());
        }
        result.push(current);
        i += 1;
    }
    
    result
}

pub fn decode(source: &str) -> String {
    let mut result = String::new();
    let mut count_str = String::new();
    
    for c in source.chars() {
        if c.is_ascii_digit() {
            count_str.push(c);
        } else {
            let count = if count_str.is_empty() {
                1
            } else {
                count_str.parse::<usize>().unwrap_or(1)
            };
            for _ in 0..count {
                result.push(c);
            }
            count_str.clear();
        }
    }
    
    result
}
```

Let me verify with the examples.

Encode "WWWWWWWWWWWWBWWWWWWWWWWWWBBBWWWWWWWWWWWWWWWWWWWWWWWWB":
- 12 W -> "12W"
- 1 B -> "B"
- 12 W -> "12W"
- 3 B -> "3B"
- 24 W -> "24W"
- 1 B -> "B"
Result: "12WB12W3B24WB" ✓

Decode "2AB3CD4E":
- "2A" -> "AA"
- "B" -> "B"
- "3C" -> "CCC"
- "D" -> "D"
- "4E" -> "EEEE"
Result: "AABCCCDEEEE" ✓

Edge cases:
- Empty string -> encode returns "", decode returns ""
- Single character -> encode returns "A" (no count), decode returns "A"

Let me check empty string for encode:
- chars is empty, loop doesn't execute, returns "" ✓

Let me check empty string for decode:
- source is empty, loop doesn't execute, returns "" ✓

The code looks good. Let me finalize it.