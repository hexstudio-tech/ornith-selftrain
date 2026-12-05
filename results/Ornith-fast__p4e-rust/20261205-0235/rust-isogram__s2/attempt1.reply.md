I'll implement the isogram checker. The approach is to iterate through the characters, track which letters we've seen (case-insensitively), and return `false` if we encounter a repeated letter. Spaces and hyphens are ignored.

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