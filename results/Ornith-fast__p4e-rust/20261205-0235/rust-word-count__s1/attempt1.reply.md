# Solution

I'll implement `word_count` by manually parsing the string character by character. A word starts with an alphanumeric character and continues while characters are alphanumeric or an apostrophe is followed by an alphanumeric character (handling contractions). Leading/trailing apostrophes act as separators.

src/lib.rs
```rust
use std::collections::HashMap;

/// Count occurrences of words.
pub fn word_count(words: &str) -> HashMap<String, u32> {
    let mut counts: HashMap<String, u32> = HashMap::new();
    let bytes = words.as_bytes();
    let mut i = 0;
    let n = bytes.len();

    while i < n {
        let c = bytes[i];
        if c.is_ascii_alphanumeric() {
            let mut start = i;
            i += 1;
            while i < n {
                let cur = bytes[i];
                if cur.is_ascii_alphanumeric() {
                    i += 1;
                } else if cur == b'\'' && i + 1 < n && bytes[i + 1].is_ascii_alphanumeric() {
                    // Apostrophe counts as part of a word only when it's
                    // between alphanumeric characters (a contraction).
                    i += 2;
                } else {
                    break;
                }
            }
            let word = String::from_utf8_lossy(&bytes[start..i]).to_lowercase();
            *counts.entry(word).or_insert(0) += 1;
        } else {
            i += 1;
        }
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
- I iterate over the raw bytes (safe since subtitles are ASCII).
- A word begins at an alphanumeric character and extends while the next byte is alphanumeric, or while an apostrophe is immediately followed by an alphanumeric character (so contractions like `that's`, `you're`, `o'clock` stay intact, but a stray apostrophe like in `'PASSWORD` or `123'` acts as a separator).
- Each extracted word is lowercased and tallied in the `HashMap`.