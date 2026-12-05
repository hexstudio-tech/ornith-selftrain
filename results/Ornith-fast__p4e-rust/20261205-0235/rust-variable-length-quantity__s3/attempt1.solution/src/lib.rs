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
        // Extract 7-bit groups, least-significant first.
        let mut groups: Vec<u8> = Vec::new();
        let mut v = value;
        while v > 0 {
            groups.push((v & 0x7f) as u8);
            v >>= 7;
        }
        // Reorder so the most-significant group comes first.
        groups.reverse();

        let len = groups.len();
        for (i, &g) in groups.iter().enumerate() {
            if i + 1 < len {
                // More bytes follow: set the continuation bit.
                result.push(g | 0x80);
            } else {
                // Last byte: leave the continuation bit clear.
                result.push(g);
            }
        }
    }
    result
}

/// Given a stream of bytes, extract all numbers which are encoded in there.
pub fn from_bytes(bytes: &[u8]) -> Result<Vec<u32>, Error> {
    let mut result = Vec::new();
    let mut current: u32 = 0;
    let mut have_data = false;

    for &byte in bytes {
        have_data = true;
        let lower_seven = (byte & 0x7f) as u32;
        // Shift the accumulator and merge the new 7 bits.
        current = current
            .checked_shl(7)
            .map(|v| v | lower_seven)
            .ok_or(Error::IncompleteNumber)?;

        if byte & 0x80 == 0 {
            // Continuation bit clear: this is the last byte of the number.
            result.push(current);
            current = 0;
            have_data = false;
        }
    }

    // If we still have an open accumulator, the stream ended mid-number.
    if have_data {
        return Err(Error::IncompleteNumber);
    }

    Ok(result)
}
