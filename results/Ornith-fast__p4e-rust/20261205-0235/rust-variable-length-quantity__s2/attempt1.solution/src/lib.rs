#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    IncompleteNumber,
}

/// Convert a list of numbers to a stream of bytes encoded with variable length encoding.
pub fn to_bytes(values: &[u32]) -> Vec<u8> {
    let mut result = Vec::new();
    for &value in values {
        if value == 0 {
            result.push(0);
            continue;
        }

        // Extract the 7-bit chunks, least significant first.
        let mut chunks: Vec<u8> = Vec::new();
        let mut v = value;
        while v > 0 {
            chunks.push((v & 0x7F) as u8);
            v >>= 7;
        }
        // Reverse so the most significant chunk comes first.
        chunks.reverse();

        // Set the continuation bit on every chunk except the last one.
        for (i, chunk) in chunks.iter().enumerate() {
            if i + 1 < chunks.len() {
                result.push(chunk | 0x80);
            } else {
                result.push(*chunk);
            }
        }
    }
    result
}

/// Given a stream of bytes, extract all numbers which are encoded in there.
pub fn from_bytes(bytes: &[u8]) -> Result<Vec<u32>, Error> {
    let mut result = Vec::new();
    let mut current: u32 = 0;
    let mut in_number = false;

    for &byte in bytes {
        in_number = true;
        current = current
            .checked_shl(7)
            .ok_or(Error::IncompleteNumber)?
            | (byte & 0x7F) as u32;

        if byte & 0x80 == 0 {
            result.push(current);
            current = 0;
            in_number = false;
        }
    }

    if in_number {
        return Err(Error::IncompleteNumber);
    }

    Ok(result)
}
