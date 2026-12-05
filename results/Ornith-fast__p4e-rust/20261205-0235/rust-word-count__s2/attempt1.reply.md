Looking at this task, I need to:
1. Extract words separated by punctuation/whitespace
2. Keep apostrophes only within contractions (between word characters)
3. Count case-insensitively

Let me trace through the example to verify my approach, then implement it.

The key insight is handling apostrophes: `That's` keeps its apostrophe (between word chars), but `'PASSWORD 123'` has leading/trailing apostrophes that act as separators.

src/lib.rs
```rust
use std::collections::HashMap;

/// Count occurrences of words.
pub fn word_count(words: &str) -> HashMap<String, u32> {
    let mut counts: HashMap<String, u32> = HashMap::new();
    let mut current = String::new();

    let mut chars = words.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_ascii_alphanumeric() {
            // Part of a word.
            current.push(c);
        } else if c == '\'' && !current.is_empty() && chars.peek().map_or(false, |&next| next.is_ascii_alphanumeric()) {
            // Apostrophe inside a contraction (between word characters) — keep it.
            current.push(c);
        } else if !current.is_empty() {
            // Separator reached — finalize the accumulated word.
            let word = std::mem::take(&mut current);
            *counts.entry(word.to_lowercase()).or_insert(0) += 1;
        }
    }

    // Finalize any trailing word.
    if !current.is_empty() {
        let word = std::mem::take(&mut current);
        *counts.entry(word.to_lowercase()).or_insert(0) += 1;
    }

    counts
}
```

Cargo.toml
```toml
[package]
name = "word_count"
version = "0.1.0"
edition = "2024"

# Not all libraries from crates.io are available in Exercism's test runner.
# The full list of available libraries is here:
# https://github.com/exercism/rust-test-runner/blob/main/local-registry/Cargo.toml
[dependencies]
```

**How it works:**

- I iterate through characters, building up the current word.
- **Alphanumeric characters** are appended to the current word.
- **Apostrophes** are only kept when the current word is non-empty *and* the next character is alphanumeric — this preserves contractions like `That's` and `o'clock`, while treating leading/trailing apostrophes (as in `'PASSWORD 123'`) as separators.
- **Any other character** acts as a separator: if there's a pending word, it's lowercased and counted.
- `std::mem::take` efficiently moves the accumulated word out without cloning.
- A final check handles a word at the very end of the input.

Tracing the example confirms the output matches exactly (`that's: 1`, `the: 2`, `password: 2`, `123: 1`, etc.).