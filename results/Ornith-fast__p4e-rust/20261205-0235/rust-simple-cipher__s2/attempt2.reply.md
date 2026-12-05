The error is because `key` is moved into the tuple before `encode(&key, s)` borrows it. I'll reorder so `encode` is called first, then construct the tuple.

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

    let encoded = encode(&key, s).unwrap();
    (key, encoded)
}
```