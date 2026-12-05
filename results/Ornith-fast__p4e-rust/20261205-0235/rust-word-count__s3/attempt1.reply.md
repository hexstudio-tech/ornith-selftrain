Looking at this task, I need to:
1. Split text into words on any punctuation/whitespace
2. Keep apostrophes that are part of contractions (between alphanumeric chars)
3. Lowercase everything for case-insensitive matching
4. Count occurrences

I'll use a character-by-character state machine approach with a peekable iterator.

src/lib.rs
```rust
use std::collections::HashMap;

/// Count occurrences of words.
pub fn word_count(words: &str) -> HashMap<String, u32> {
    let mut counts: HashMap<String, u32> = HashMap::new();
    let mut current_word = String::new();

    let mut chars = words.chars().peekable();

    while let Some(c) = chars.next() {
        let next_is_alnum = chars.peek().map_or(false, |&nc| nc.is_alphanumeric());

        if c.is_alphanumeric() {
            current_word.push(c.to_ascii_lowercase());
        } else if c == '\'' && !current_word.is_empty() && next_is_alnum {
            // Keep apostrophes that connect two alphanumeric characters
            // (e.g. "that's", "you're"), but treat standalone quotes as separators.
            current_word.push(c);
        } else if !current_word.is_empty() {
            let word = std::mem::take(&mut current_word);
            *counts.entry(word).or_insert(0) += 1;
        }
    }

    if !current_word.is_empty() {
        let word = std::mem::take(&mut current_word);
        *counts.entry(word).or_insert(0) += 1;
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

- I iterate through characters with a `peekable` iterator so I can look ahead.
- **Alphanumeric characters** are lowercased and appended to the current word.
- **Apostrophes** are only kept when the current word is non-empty *and* the next character is alphanumeric — this correctly handles contractions like `that's` while treating standalone quotes (like `'PASSWORD'`) as separators.
- **Any other character** (punctuation, whitespace) acts as a separator: if we have a accumulated word, it's counted and the buffer is cleared.
- After the loop, any remaining word is counted.

Tracing the example `"That's the password: 'PASSWORD 123'!", cried the Special Agent.\nSo I fled.` produces exactly the expected mapping (`that's`, `the`, `password` counted twice, `123`, etc.).