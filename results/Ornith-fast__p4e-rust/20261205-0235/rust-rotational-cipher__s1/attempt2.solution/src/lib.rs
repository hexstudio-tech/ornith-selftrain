pub fn rotate(input: &str, key: u8) -> String {
    input
        .chars()
        .map(|c| {
            if c.is_ascii_lowercase() {
                let shifted = (c as u8 - b'a' + key) % 26;
                (b'a' + shifted) as char
            } else if c.is_ascii_uppercase() {
                let shifted = (c as u8 - b'A' + key) % 26;
                (b'A' + shifted) as char
            } else {
                c
            }
        })
        .collect()
}
