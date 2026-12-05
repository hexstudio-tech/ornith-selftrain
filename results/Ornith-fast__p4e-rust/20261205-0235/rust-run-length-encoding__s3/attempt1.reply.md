# Run-Length Encoding

I'll implement both `encode` and `decode` functions. The key idea is to iterate through characters, grouping consecutive identical ones for encoding, and parsing counts followed by characters for decoding.

src/lib.rs
```rust
pub fn encode(source: &str) -> String {
    let chars: Vec<char> = source.chars().collect();
    let mut result = String::new();
    let mut i = 0;

    while i < chars.len() {
        let current = chars[i];
        let mut count = 1;

        while i + count < chars.len() && chars[i + count] == current {
            count += 1;
        }

        if count > 1 {
            result.push_str(&count.to_string());
        }
        result.push(current);
        i += count;
    }

    result
}

pub fn decode(source: &str) -> String {
    let chars: Vec<char> = source.chars().collect();
    let mut result = String::new();
    let mut i = 0;

    while i < chars.len() {
        let mut count_str = String::new();

        while i < chars.len() && chars[i].is_ascii_digit() {
            count_str.push(chars[i]);
            i += 1;
        }

        if i < chars.len() {
            let count: usize = if count_str.is_empty() {
                1
            } else {
                count_str.parse().unwrap()
            };
            let ch = chars[i];
            for _ in 0..count {
                result.push(ch);
            }
            i += 1;
        }
    }

    result
}
```

**How it works:**

- **`encode`**: Walks through the characters, counting how many times each character repeats consecutively. If the count is greater than 1, it prepends the count to the character; otherwise it just emits the single character.

- **`decode`**: Walks through the encoded string, accumulating any consecutive digits into a count string. When it hits a non-digit character, it parses the accumulated count (defaulting to 1 if empty) and appends that character the appropriate number of times.

Both handle the empty string correctly (returning `""`), and the count-optional behavior (runs of length 1 emit no number) matches the specification.