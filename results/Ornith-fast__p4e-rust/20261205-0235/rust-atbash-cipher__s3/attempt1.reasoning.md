Let me implement the Atbash cipher in Rust.

The Atbash cipher maps 'a' to 'z', 'b' to 'y', etc. The transformation for a lowercase letter `c` is: `'z' - (c - 'a')` which equals `'a' + 'z' - c`.

For encoding:
- Convert to lowercase
- Keep only letters and digits
- Letters are transformed via Atbash
- Digits remain unchanged
- Output is grouped in chunks of 5 letters separated by spaces

For decoding:
- The Atbash cipher is its own inverse, so decoding uses the same transformation
- Remove spaces from the input
- Keep only letters and digits (though decoding input should already be clean)
- Apply Atbash transformation

Let me write the implementation.

```rust
/// "Encipher" with the Atbash cipher.
pub fn encode(plain: &str) -> String {
    let mut result = String::new();
    let mut count = 0;
    for c in plain.chars() {
        if c.is_ascii_alphabetic() {
            let lower = c.to_ascii_lowercase();
            let transformed = b'z' - (lower as u8 - b'a');
            if count == 5 {
                result.push(' ');
                count = 0;
            }
            result.push(transformed as char);
            count += 1;
        } else if c.is_ascii_digit() {
            if count == 5 {
                result.push(' ');
                count = 0;
            }
            result.push(c);
            count += 1;
        }
    }
    result
}

/// "Decipher" with the Atbash cipher.
pub fn decode(cipher: &str) -> String {
    let mut result = String::new();
    for c in cipher.chars() {
        if c.is_ascii_alphabetic() {
            let lower = c.to_ascii_lowercase();
            let transformed = b'z' - (lower as u8 - b'a');
            result.push(transformed as char);
        } else if c.is_ascii_digit() {
            result.push(c);
        }
    }
    result
}
```

Let me verify with the examples:
- Encoding `test` gives `gvhg`
  - t -> g: 'z' - ('t' - 'a') = 'z' - (19) = 122 - 19 = 103 = 'g' ✓
  - e -> v: 'z' - ('e' - 'a') = 'z' - 4 = 122 - 4 = 118 = 'v' ✓
  - s -> h: 'z' - ('s' - 'a') = 'z' - 18 = 122 - 18 = 104 = 'h' ✓
  - t -> g: 'z' - ('t' - 'a') = 'z' - 19 = 103 = 'g' ✓
  - Result: `gvhg` ✓

- Encoding `x123 yes` gives `c123b vh`
  - x -> c: 'z' - ('x' - 'a') = 'z' - 23 = 122 - 23 = 99 = 'c' ✓
  - 1, 2, 3 unchanged
  - count after x,1,2,3 = 4
  - y -> b: 'z' - ('y' - 'a') = 'z' - 24 = 122 - 24 = 98 = 'b' ✓
  - e -> v: 'z' - ('e' - 'a') = 'z' - 4 = 118 = 'v' ✓
  - count after x,1,2,3,y = 5, so space, then e -> v
  - Result: `c123b vh` ✓

- Decoding `gvhg` gives `test` ✓ (Atbash is its own inverse)

Looks correct. Let me finalize.