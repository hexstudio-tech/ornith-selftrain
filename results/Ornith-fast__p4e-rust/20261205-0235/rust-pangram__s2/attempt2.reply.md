The error is because `to_ascii_lowercase()` returns a `char`, not an `Option`. Let me fix the code:

src/lib.rs
```rust
/// Determine whether a sentence is a pangram.
pub fn is_pangram(sentence: &str) -> bool {
    let mut found = [false; 26];
    for c in sentence.chars() {
        if let Some(lower) = c.to_ascii_lowercase().to_digit(10) {
            // not what we want
        }
    }
    found.iter().all(|&f| f)
}
```

Wait, that's not right either. Let me write it correctly:

src/lib.rs
```rust
/// Determine whether a sentence is a pangram.
pub fn is_pangram(sentence: &str) -> bool {
    let mut found = [false; 26];
    for c in sentence.chars() {
        if let Some(lower) = c.to_ascii_lowercase().to_ascii_alphabetic() {
            found[(lower - b'a') as usize] = true;
        }
    }
    found.iter().all(|&f| f)
}
```

`to_ascii_alphabetic()` returns an `Option<u8>`, which is what I need. This checks that the character is an ASCII letter and returns its lowercase byte value.