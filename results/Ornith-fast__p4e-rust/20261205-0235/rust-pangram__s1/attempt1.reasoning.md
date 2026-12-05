Let me solve this pangram exercise in Rust.

A pangram contains every letter of the alphabet at least once, case insensitive. I need to check if all 26 English letters appear.

Let me write the solution:

```rust
/// Determine whether a sentence is a pangram.
pub fn is_pangram(sentence: &str) -> bool {
    let mut seen = [false; 26];
    for c in sentence.chars() {
        if let Some(c) = c.to_ascii_lowercase().to_ascii_alpha() {
            // Actually let me think
        }
    }
}
```

Let me write a cleaner version:

```rust
/// Determine whether a sentence is a pangram.
pub fn is_pangram(sentence: &str) -> bool {
    let mut letters = [false; 26];
    for c in sentence.chars() {
        if c.is_ascii_alphabetic() {
            let idx = c.to_ascii_lowercase() as usize - 'a' as usize;
            letters[idx] = true;
        }
    }
    letters.iter().all(|&l| l)
}
```

This works. Let me verify: `is_ascii_alphabetic()` checks if it's a-z or A-Z. Then we convert to lowercase and compute the index. Finally check all are true.

Alternatively, a more idiomatic approach:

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

But this uses a collection. The array approach is fine and doesn't need extra dependencies.

Let me go with the array approach as it's clean and efficient.

I'll update src/lib.rs only.