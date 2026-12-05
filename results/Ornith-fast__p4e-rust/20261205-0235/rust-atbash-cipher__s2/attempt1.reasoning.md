Let me implement the Atbash cipher in Rust.

The Atbash cipher maps 'a' to 'z', 'b' to 'y', etc. The formula for a letter is: `cipher_char = 'z' - (char - 'a')` where char is the lowercase letter.

For encoding:
- Convert all text to lowercase
- Keep numbers unchanged
- Exclude punctuation
- Group output in groups of 5 letters separated by spaces

For decoding:
- Apply the same transformation (Atbash is its own inverse)
- Remove the spaces (grouping)
- Keep numbers unchanged
- Exclude punctuation

Let me write the implementation.

```rust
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
                (b'z' - (c - b'a')) as char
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
                (b'z' - (c - b'a')) as char
            };
            result.push(decoded);
        }
    }
    result
}
```

This looks correct. Let me verify with the examples.

Encoding `test`:
- t -> z - (t - a) = z - (116 - 97) = z - 19 = 122 - 19 = 103 = 'g'
- e -> z - (e - a) = z - 4 = 122 - 4 = 118 = 'v'
- s -> z - (s - a) = z - 18 = 122 - 18 = 104 = 'h'
- t -> 'g'
Result: `gvhg` ✓

Encoding `x123 yes`:
- x -> z - (x - a) = z - 23 = 122 - 23 = 99 = 'c'
- 1 -> '1'
- 2 -> '2'
- 3 -> '3'
- (space) -> skip
- y -> z - (y - a) = z - 24 = 122 - 24 = 98 = 'b'
- e -> 'v'
- s -> 'h'
So far: `c123bvh`, then group into 5: `c123b vh` ✓

Decoding `gvhg`:
- g -> z - (g - a) = z - 6 = 122 - 6 = 116 = 't'
- v -> z - (v - a) = z - 21 = 122 - 21 = 101 = 'e'
- h -> z - (h - a) = z - 7 = 122 - 7 = 115 = 's'
- g -> 't'
Result: `test` ✓

Great, the implementation is correct.

Let me finalize the file content.