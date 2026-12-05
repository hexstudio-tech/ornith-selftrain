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
    let encoded = encode(&key, s).unwrap();
    (key, encoded)
}
