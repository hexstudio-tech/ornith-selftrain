The task is to implement a pangram checker in Rust. Let me write the solution.

A pangram contains every letter of the English alphabet at least once, case insensitive.

Let me implement this using a set of characters.

```rust
/// Determine whether a sentence is a pangram.
pub fn is_pangram(sentence: &str) -> bool {
    let mut letters = [false; 26];
    for c in sentence.chars() {
        if let Some(c) = c.to_ascii_lowercase().to_digit(10) {
            // not a letter
        }
    }
    // Better approach
}
```

Let me write a cleaner version:

```rust
/// Determine whether a sentence is a pangram.
pub fn is_pangram(sentence: &str) -> bool {
    sentence
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .map(|c| c.to_ascii_lowercase())
        .collect::<std::collections::HashSet<_>>()
        .len()
        == 26
}
```

This works. Let me finalize.