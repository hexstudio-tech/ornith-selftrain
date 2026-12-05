The task is to implement an isogram checker in Rust. An isogram is a word or phrase without a repeating letter, but spaces and hyphens can repeat.

Let me implement the `check` function in `src/lib.rs`.

The approach:
1. Convert the candidate to lowercase (to handle case-insensitivity, since "isograms" with repeated 's' - but also need to handle like "Alphabet" which has repeated 'a').
2. Filter out non-letter characters (spaces, hyphens).
3. Check if there are any repeating letters.

Let me write the code:

```rust
pub fn check(candidate: &str) -> bool {
    let mut seen = std::collections::HashSet::new();
    for ch in candidate.chars() {
        if ch.is_ascii_alphabetic() {
            let lower = ch.to_ascii_lowercase();
            if !seen.insert(lower) {
                return false;
            }
        }
    }
    true
}
```

This handles ASCII letters. But what about non-ASCII letters? The problem examples are all ASCII. Let me think about whether to use `is_alphabetic` which is Unicode-aware.

Actually, let me use a more general approach with Unicode. But `to_lowercase` can produce multiple chars for some Unicode characters. For simplicity and correctness with the standard test cases, ASCII handling should be fine. But let me make it more robust.

Actually, the standard Exercism isogram tests include things like "thumbscrew-japingly", "Hjalmter", etc. Let me use a HashSet of characters.

Let me use:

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

This is Unicode-aware. `to_lowercase()` returns an iterator, and we take the first char. This handles most cases.

Let me finalize this. I'll write the complete file.

Let me keep it clean and simple. I'll use the ASCII approach for simplicity but actually Unicode is safer. Let me go with the Unicode approach.

Actually, let me reconsider. The `to_lowercase().next().unwrap()` could panic if... no, if `ch.is_alphabetic()` then `to_lowercase()` will yield at least one char. So it's safe.

Let me write the final version.