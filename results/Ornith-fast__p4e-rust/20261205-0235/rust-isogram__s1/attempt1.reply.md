Looking at this problem, I need to:
1. Iterate through each character of the string
2. Only consider alphabetic characters (ignore spaces and hyphens)
3. Normalize case (case-insensitive)
4. Check for any repeating letters

```rust
pub fn check(candidate: &str) -> bool {
    let mut seen = std::collections::HashSet::new();
    for ch in candidate.chars() {
        if ch.is_alphabetic() {
            for lower in ch.to_lowercase() {
                if !seen.insert(lower) {
                    return false;
                }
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

**How it works:**

- I use a `HashSet` to track letters I've already encountered.
- For each character, I check `is_alphabetic()` — this automatically skips spaces, hyphens, and other non-letter characters, which are allowed to repeat.
- I use `to_lowercase()` to normalize case, making the check case-insensitive (so `A` and `a` are treated as the same letter). I use `to_lowercase()` rather than `to_ascii_lowercase()` so Unicode letters are handled correctly.
- `HashSet::insert` returns `false` if the value was already present, which is how I detect a repeat and return `false`.
- If the loop completes without finding repeats, I return `true`.