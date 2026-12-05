Looking at this task, I need to implement the Vigenère cipher with:
1. `encode` - shift plaintext letters by key-derived amounts
2. `decode` - reverse the shift
3. `encode_random` - generate a random 100-char lowercase key and encode

I need to validate that both key and plaintext consist only of lowercase letters, returning `None` otherwise.

src/lib.rs
```rust
pub fn encode(key: &str, s: &str) -> Option<String> {
    if !is_valid(key) || !is_valid(s) {
        return None;
    }

    let key_chars: Vec<char> = key.chars().collect();
    let mut result = String::with_capacity(s.len());

    for (i, c) in s.chars().enumerate() {
        let shift = (key_chars[i % key_chars.len()] as u8 - b'a') as usize;
        let original = (c as u8 - b'a') as usize;
        let new = (original + shift) % 26;
        result.push((b'a' + new as u8) as char);
    }

    Some(result)
}

pub fn decode(key: &str, s: &str) -> Option<String> {
    if !is_valid(key) || !is_valid(s) {
        return None;
    }

    let key_chars: Vec<char> = key.chars().collect();
    let mut result = String::with_capacity(s.len());

    for (i, c) in s.chars().enumerate() {
        let shift = (key_chars[i % key_chars.len()] as u8 - b'a') as usize;
        let encoded = (c as u8 - b'a') as usize;
        let new = (encoded + 26 - shift) % 26;
        result.push((b'a' + new as u8) as char);
    }

    Some(result)
}

pub fn encode_random(s: &str) -> (String, String) {
    let key: String = (0..100)
        .map(|_| (b'a' + rand::random::<u8>() % 26) as char)
        .collect();
    (key, encode(&key, s).unwrap())
}

fn is_valid(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|c| c.is_ascii_lowercase())
}
```

Cargo.toml
```toml
[package]
name = "simple_cipher"
version = "0.1.0"
edition = "2024"

# Not all libraries from crates.io are available in Exercism's test runner.
# The full list of available libraries is here:
# https://github.com/exercism/rust-test-runner/blob/main/local-registry/Cargo.toml
[dependencies]
rand = "0.10"
```

**Explanation:**

- **`encode`**: For each character in the plaintext, I look up the corresponding key character (wrapping via `i % key_chars.len()`), compute the shift amount (`key_char - 'a'`), and rotate the plaintext char by that amount modulo 26.
- **`decode`**: Same key indexing, but reverses the shift with `(encoded + 26 - shift) % 26` to avoid negative values.
- **`is_valid`**: Returns `None` when either the key or the string is empty or contains characters outside `a`-`z` (matching the cipher's requirements).
- **`encode_random`**: Builds a 100-character key of random lowercase letters using `rand`, then encodes `s` with it.