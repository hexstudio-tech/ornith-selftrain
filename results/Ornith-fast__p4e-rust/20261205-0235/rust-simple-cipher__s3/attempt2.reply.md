The error occurs because `key` is moved into the tuple before being borrowed by `encode`. I'll compute the encode result first, then return both values.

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
    let encoded = encode(&key, s).unwrap();
    (key, encoded)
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