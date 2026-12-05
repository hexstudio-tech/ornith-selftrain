I'll solve this pangram exercise by tracking which letters appear in the sentence.

src/lib.rs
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

The approach:
- Create a boolean array of 26 entries, one for each letter of the alphabet.
- Iterate through each character, and for ASCII alphabetic characters, mark the corresponding index as `true` (converting to lowercase first for case insensitivity).
- Return `true` only if every entry is `true`, meaning all 26 letters appeared.

This avoids any external dependencies and handles the case-insensitivity requirement by normalizing to lowercase.