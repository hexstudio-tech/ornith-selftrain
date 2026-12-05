## Analysis

For VLQ encoding, I split each value into 7-bit groups (least significant first), then emit them most-significant-first, setting the continuation bit (bit 7) on every byte except the last.

For decoding, I reconstruct each number by accumulating 7-bit payloads, checking for overflow, and flagging a trailing continuation bit as `IncompleteNumber`.

Let me verify against the examples:
- `0x80` → groups `[0, 1]` → `[0x81, 0x00]` ✓
- `0x3FFF` → groups `[127, 127]` → `[0xFF, 0x7F]` ✓
- `0x1FFFFF` → groups `[127, 127, 1]` → `[0xFF, 0xFF, 0x7F]` ✓

```
src/lib.rs
```
```rust
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    IncompleteNumber,
}

/// Convert a list of numbers to a stream of bytes encoded with variable length encoding.
pub fn to_bytes(values: &[u32]) -> Vec<u8> {
    let mut result = Vec::new();
    for &value in values {
        // Extract 7-bit groups, least-significant first.
        let mut groups: Vec<u8> = Vec::new();
        let mut v = value;
        loop {
            groups.push((v & 0x7F) as u8);
            v >>= 7;
            if v == 0 {
                break;
            }
        }
        // Emit most-significant group first.
        groups.reverse();
        for (i, group) in groups.iter().enumerate() {
            if i + 1 < groups.len() {
                // Not the last byte: set the continuation bit.
                result.push(group | 0x80);
            } else {
                // Last byte: continuation bit stays clear.
                result.push(*group);
            }
        }
    }
    result
}

/// Given a stream of bytes, extract all numbers which are encoded in there.
pub fn from_bytes(bytes: &[u8]) -> Result<Vec<u32>, Error> {
    let mut result = Vec::new();
    let mut current: u32 = 0;
    let mut in_progress = false;

    for &byte in bytes {
        in_progress = true;
        let payload = (byte & 0x7F) as u32;

        // Accumulate the next 7-bit group, guarding against overflow past u32.
        current = match current.checked_shl(7) {
            Some(shifted) => shifted
                .checked_add(payload)
                .ok_or(Error::IncompleteNumber)?,
            None => return Err(Error::IncompleteNumber),
        };

        if byte & 0x80 == 0 {
            // Continuation bit clear: this is the final byte of the number.
            result.push(current);
            current = 0;
            in_progress = false;
        }
    }

    if in_progress {
        // The stream ended while a number was still being accumulated.
        return Err(Error::IncompleteNumber);
    }

    Ok(result)
}
```