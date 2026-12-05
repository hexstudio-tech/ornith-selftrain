/// "Encipher" with the Atbash cipher.
pub fn encode(plain: &str) -> String {
    let mut result = String::new();
    let mut count = 0;

    for ch in plain.chars() {
        if ch.is_ascii_alphanumeric() {
            let c = ch.to_ascii_lowercase();
            let encoded = if c.is_ascii_digit() {
                c
            } else {
                let byte = c.as_u8();
                (b'z' - (byte - b'a')) as char
            };

            if count == 5 {
                result.push(' ');
                count = 0;
            }
            result.push(encoded);
            count += 1;
        }
    }

    result
}

/// "Decipher" with the Atbash cipher.
pub fn decode(cipher: &str) -> String {
    let mut result = String::new();

    for ch in cipher.chars() {
        if ch.is_ascii_alphanumeric() {
            let c = ch.to_ascii_lowercase();
            let decoded = if c.is_ascii_digit() {
                c
            } else {
                let byte = c.as_u8();
                (b'z' - (byte - b'a')) as char
            };
            result.push(decoded);
        }
    }

    result
}
