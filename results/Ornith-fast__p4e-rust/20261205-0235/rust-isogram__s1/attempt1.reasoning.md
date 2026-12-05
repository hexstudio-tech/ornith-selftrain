Let me solve the isogram problem in Rust.

An isogram is a word or phrase without a repeating letter. Spaces and hyphens can repeat.

I need to:
1. Filter out non-letter characters (or just track letters)
2. Convert to lowercase to handle case-insensitivity
3. Check for repeating letters

Let me write the solution:

```rust
pub fn check(candidate: &str) -> bool {
    let mut seen = std::collections::HashSet::new();
    for ch in candidate.chars() {
        if ch.is_alphabetic() {
            let lower = ch.to_ascii_lowercase();
            if !seen.insert(lower) {
                return false;
            }
        }
    }
    true
}
```

This handles the case-insensitivity and ignores spaces and hyphens.

Let me verify with the examples:
- lumberjacks: l, u, m, b, e, r, j, a, c, k - all unique → true
- background: b, a, c, k, g, r, o, u, n, d - all unique → true
- downstream: d, o, w, n, s, t, r, e, a, m - all unique → true
- six-year-old: s, i, x, y, e, a, r, o, l, d - all unique (hyphens ignored) → true
- isograms: i, s, o, g, r, a, m, s - s repeats → false

Wait, the standard Exercism isogram tests also handle unicode. Let me use `to_lowercase()` but that returns a String. For unicode, I should handle multi-byte characters. Let me use a HashSet of char with to_lowercase.

Actually, for robustness, let me handle unicode properly. But `to_ascii_lowercase` only handles ASCII. For unicode letters, I could use `to_lowercase()` which returns an iterator over chars.

Let me think about whether to handle unicode. The Exercism isogram exercise does have unicode test cases like "subdermatoglyphic" and also some unicode ones. Let me handle it properly.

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

This handles unicode properly. Let me go with this version.

Actually, let me keep it simpler but still correct. The standard test cases are ASCII. But to be safe with unicode, I'll use to_lowercase.

Let me finalize.