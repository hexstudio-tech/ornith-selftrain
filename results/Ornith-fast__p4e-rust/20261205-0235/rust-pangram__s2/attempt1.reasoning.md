Let me solve this pangram exercise in Rust.

The task is to determine if a sentence contains every letter of the English alphabet (a-z) at least once, case-insensitively.

Let me write the solution:

```rust
/// Determine whether a sentence is a pangram.
pub fn is_pangram(sentence: &str) -> bool {
    let mut letters = [false; 26];
    for c in sentence.chars() {
        if let Some(c) = c.to_ascii_lowercase() {
            if c.is_ascii_alphabetic() {
                let index = (c as u8 - b'a') as usize;
                letters[index] = true;
            }
        }
    }
    letters.iter().all(|&found| found)
}
```

Let me refine this. I can simplify:

```rust
/// Determine whether a sentence is a pangram.
pub fn is_pangram(sentence: &str) -> bool {
    sentence
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .map(|c| c.to_ascii_lowercase())
        .collect::<std::collections::BTreeSet<_>>()
        .len()
        == 26
}
```

Both approaches work. Let me go with the array approach as it doesn't require importing a set, though BTreeSet is fine too.

Let me use the simple array approach:

```rust
/// Determine whether a sentence is a pangram.
pub fn is_pangram(sentence: &str) -> bool {
    let mut found = [false; 26];
    for c in sentence.chars() {
        if let Some(lower) = c.to_ascii_lowercase() {
            if lower.is_ascii_alphabetic() {
                found[(lower as u8 - b'a') as usize] = true;
            }
        }
    }
    found.iter().all(|&f| f)
}
```

This is clean and efficient. Let me finalize.