pub fn rotate(input: &str, key: u8) -> String {
    input
        .chars()
        .map(|c| {
            if c.is_ascii_lowercase() {
                let shifted = (c as u32 - b'a' as u32 + key as u32) % 26;
                (b'a' as u32 + shifted) as char
            } else if c.is_ascii_uppercase() {
                let shifted = (c as u32 - b'A' as u32 + key as u32) % 26;
                (b'A' as u32 + shifted) as char
            } else {
                c
            }
        })
        .collect()
}
