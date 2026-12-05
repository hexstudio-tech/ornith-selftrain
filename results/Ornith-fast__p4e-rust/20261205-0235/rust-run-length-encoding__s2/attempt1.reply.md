# Run-Length Encoding Implementation

I'll implement both `encode` and `decode` functions using a character-by-character iteration approach.

**`encode`**: Walk through consecutive characters, counting runs, and emit the count (only when > 1) followed by the character.

**`decode`**: Accumulate digits into a count string; when a non-digit character appears, repeat it the accumulated count times (defaulting to 1).

src/lib.rs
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

    // Flush the final run.
    if count > 1 {
        result.push_str(&count.to_string());
    }
    result.push(current);

    result
}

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