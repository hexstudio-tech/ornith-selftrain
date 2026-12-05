Let me implement run-length encoding and decoding in Rust.

For `encode`:
- Iterate through the source string
- Count consecutive identical characters
- When the character changes, append the count (if > 1) and the character

For `decode`:
- Iterate through the encoded string
- Accumulate digits to form a count
- When we hit a non-digit character, repeat it count times (default 1 if no count)

Let me write the code.

```rust
pub fn encode(source: &str) -> String {
    let mut result = String::new();
    let chars: Vec<char> = source.chars().collect();
    
    if chars.is_empty() {
        return result;
    }
    
    let mut current = chars[0];
    let mut count = 1;
    
    for &c in &chars[1..] {
        if c == current {
            count += 1;
        } else {
            if count > 1 {
                result.push_str(&count.to_string());
            }
            result.push(current);
            current = c;
            count = 1;
        }
    }
    
    // Handle the last run
    if count > 1 {
        result.push_str(&count.to_string());
    }
    result.push(current);
    
    result
}
```

For decode:

```rust
pub fn decode(source: &str) -> String {
    let mut result = String::new();
    let mut count_str = String::new();
    
    for c in source.chars() {
        if c.is_ascii_digit() {
            count_str.push(c);
        } else {
            let count = count_str.parse::<usize>().unwrap_or(1);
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
- 12 W's -> "12W"
- 1 B -> "B"
- 12 W's -> "12W"
- 3 B's -> "3B"
- 24 W's -> "24W"
- 1 B -> "B"
Result: "12WB12W3B24WB" ✓

Decode "2AB3CD4E":
- "2A" -> "AA"
- "B" -> "B"
- "3C" -> "CCC"
- "D" -> "D"
- "4E" -> "EEEE"
Result: "AABCCCDEEEE" ✓

Let me also handle edge cases like empty string.

Encode "" -> "" ✓ (handled by early return)
Decode "" -> "" ✓ (loop doesn't execute)

The code looks good. Let me finalize.