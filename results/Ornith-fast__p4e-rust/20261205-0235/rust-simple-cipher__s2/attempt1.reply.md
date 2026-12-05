Looking at this task, I need to implement a Vigenère cipher with proper key validation (key must be non-empty and all lowercase letters), plus a random key generator.

Let me verify my logic against the spec examples:
- `"abcd"` + `"hello"` → h+0=a→h, e+1=b→f, l+2=c→n, l+3=d→o, o+0=a→o = `"hfnoo"` ✓
- `"dddddd"` + `"iamapandabear"` → each +3 = `"ldpdsdqgdehdu"` ✓

For decode, I subtract the shift (adding 26 to avoid underflow).

src/lib.rs
```rust
fn is_valid_key(key: &str) -> bool {
    !key.is_empty() && key.bytes().all(|b| b.is_ascii_lowercase())
}

pub fn encode(key: &str, s: &str) -> Option<String> {
    if !is_valid_key(key) {
        return None;
    }

    let key_bytes: Vec<u8> = key.bytes().collect();
    let mut result = String::with_capacity(s.len());

    for (i, c) in s.chars().enumerate() {
        if c.is_ascii_lowercase() {
            let shift = (key_bytes[i % key_bytes.len()] - b'a') as u8;
            let shifted = (c as u8 - b'a' + shift) % 26;
            result.push((shifted + b'a') as char);
        } else {
            result.push(c);
        }
    }

    Some(result)
}

pub fn decode(key: &str, s: &str) -> Option<String> {
    if !is_valid_key(key) {
        return None;
    }

    let key_bytes: Vec<u8> = key.bytes().collect();
    let mut result = String::with_capacity(s.len());

    for (i, c) in s.chars().enumerate() {
        if c.is_ascii_lowercase() {
            let shift = (key_bytes[i % key_bytes.len()] - b'a') as u8;
            let shifted = (c as u8 - b'a' + 26 - shift) % 26;
            result.push((shifted + b'a') as char);
        } else {
            result.push(c);
        }
    }

    Some(result)
}

pub fn encode_random(s: &str) -> (String, String) {
    let key: String = (0..100)
        .map(|_| (b'a' + rand::random::<u8>() % 26) as char)
        .collect();

    (key, encode(&key, s).unwrap())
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

Key design decisions:
- **Key validation**: Both `encode` and `decode` return `None` for an empty key or any key containing non-lowercase characters (uppercase, digits, spaces, etc.), which is the standard Vigenère cipher contract.
- **Shift computation**: `key_char - 'a'` gives the shift distance (0-25). Encoding adds the shift, decoding subtracts it (adding 26 before the modulo to prevent underflow).
- **Key wrapping**: `i % key_bytes.len()` cycles through the key as needed.
- **Non-lowercase plaintext characters**: preserved as-is (only letters are shifted).
- **`encode_random`**: generates exactly 100 lowercase letters using `rand::random::<u8>() % 26`, then reuses `encode` to guarantee correctness.