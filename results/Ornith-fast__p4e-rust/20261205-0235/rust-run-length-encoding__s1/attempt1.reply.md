Looking at this task, I need to implement run-length encoding (compressing consecutive characters) and decoding (reconstructing the original).

Let me verify my logic against the examples:
- `encode`: count consecutive identical chars, prefix count only if > 1
- `decode`: accumulate digits as count, then repeat the following char (default 1 if no count)

Both handle empty strings and single characters correctly.

src/lib.rs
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