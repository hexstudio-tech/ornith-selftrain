The `camelcase` test expects each uppercase letter within a word to start a new word (e.g., "HyperText Markup Language" → "HTML"). I need to track word boundaries within words, not just at the first alphabetic character.

src/lib.rs
```rust
pub fn abbreviate(phrase: &str) -> String {
    phrase
        .split(|c: char| c.is_whitespace() || c == '-' || c == '_')
        .filter_map(|word| {
            let mut is_new_word = true;
            let mut acronym = String::new();
            for c in word.chars() {
                if c.is_alphabetic() {
                    if is_new_word {
                        acronym.push(c.to_ascii_uppercase());
                        is_new_word = false;
                    } else if c.is_uppercase() {
                        acronym.push(c);
                        is_new_word = true;
                    }
                }
            }
            if acronym.is_empty() {
                None
            } else {
                Some(acronym)
            }
        })
        .collect()
}
```

Cargo.toml
```toml
[package]
name = "acronym"
version = "0.1.0"
edition = "2024"

# Not all libraries from crates.io are available in Exercism's test runner.
# The full list of available libraries is here:
# https://github.com/exercism/rust-test-runner/blob/main/local-registry/Cargo.toml
[dependencies]
```