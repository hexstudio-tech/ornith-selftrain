## Analysis

I need to implement the Vigenère cipher with three functions. Key considerations:

1. **`encode`/`decode`** return `Option<String>`, meaning they must return `None` for invalid keys (empty or containing non-lowercase characters).
2. **Shift logic**: each plaintext letter is shifted by `(key_char - 'a')`, wrapping around the key and the alphabet.
3. **`decode`** reverses the shift by adding 26 before taking modulo.
4. **`encode_random`** generates a 100-char lowercase key and encodes.

Let me verify with the examples:
- `encode("dddddd", "iamapandabear")`: shift 3 → `"ldpdsdqgdehdu"` ✓
- `encode("abcd", "hello")`: shifts 0,1,2,3,0 → `"hfnoo"` ✓

## Implementation

src/lib.rs
```rust
pub fn encode(key: &str, s: &str) -> Option<String> {
    if key.is_empty() || !key.bytes().all(|b| b.is_ascii_lowercase()) {
        return None;
    }

    let key_bytes: Vec<u8> = key.bytes().collect();
    let mut result = String::with_capacity(s.len());

    for (i, c) in s.bytes().enumerate() {
        let shift = key_bytes[i % key_bytes.len()] - b'a';
        let encoded = (c - b'a' + shift) % 26 + b'a';
        result.push(encoded as char);
    }

    Some(result)
}

pub fn decode(key: &str, s: &str) -> Option<String> {
    if key.is_empty() || !key.bytes().all(|b| b.is_ascii_lowercase()) {
        return None;
    }

    let key_bytes: Vec<u8> = key.bytes().collect();
    let mut result = String::with_capacity(s.len());

    for (i, c) in s.bytes().enumerate() {
        let shift = key_bytes[i % key_bytes.len()] - b'a';
        let decoded = (c - b'a' + 26 - shift) % 26 + b'a';
        result.push(decoded as char);
    }

    Some(result)
}

pub fn encode_random(s: &str) -> (String, String) {
    let key: String = (0..100)
        .map(|_| {
            let idx = rand::random::<u8>() % 26;
            (b'a' + idx) as char
        })
        .collect();
    (key, encode(&key, s).unwrap())
}
```

Cargo.toml (unchanged)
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

**Notes on the implementation:**
- **Key validation**: Both `encode` and `decode` reject empty keys and keys containing any non-`a`-`z` bytes, returning `None`.
- **Shift computation**: `key_bytes[i % len] - b'a'` gives the shift distance (0–25); the modulo wraps the key around the plaintext.
- **Encoding**: `(char - 'a' + shift) % 26 + 'a'` keeps results within `a`-`z`.
- **Decoding**: adds `26` before the modulo so the subtraction never underflows.
- **`encode_random`**: builds a 100-char key using `rand::random::<u8>() % 26`, then encodes — guaranteeing `decode(key, encoded)` round-trips back to the original.