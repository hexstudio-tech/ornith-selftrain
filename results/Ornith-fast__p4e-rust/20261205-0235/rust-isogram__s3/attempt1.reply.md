src/lib.rs
```rust
use std::collections::HashSet;

pub fn check(candidate: &str) -> bool {
    let mut seen: HashSet<char> = HashSet::new();
    for ch in candidate.chars() {
        if ch.is_alphabetic() {
            let lower = ch.to_lowercase().next().unwrap();
            if !seen.insert(lower) {
                return false;
            }
        }
    }
    true
}
```

Cargo.toml
```toml
[package]
name = "isogram"
version = "0.1.0"
edition = "2024"

# Not all libraries from crates.io are available in Exercism's test runner.
# The full list of available libraries is here:
# https://github.com/exercism/rust-test-runner/blob/main/local-registry/Cargo.toml
[dependencies]
```