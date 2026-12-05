Let me implement the Atbash cipher in Rust.

The Atbash cipher:
- Plain: abcdefghijklmnopqrstuvwxyz
- Cipher: zyxwvutsrqponmlkjihgfedcba

So 'a' -> 'z', 'b' -> 'y', etc. The transformation is: for a letter c, the cipher is 'z' - (c - 'a') = 'a' + 'z' - c.

Rules:
- All text encoded as lowercase letters.
- Numbers left unchanged.
- Punctuation excluded.
- Ciphertext is written in groups of 5 letters (for encoding).
- Decoding doesn't group (based on examples, decoding gives continuous output).

Let me look at the examples:
- Encoding `test` gives `gvhg` (4 letters, no grouping needed since less than 5)
- Encoding `x123 yes` gives `c123b vh`
  - x -> c, 123 stays, y -> b, e -> v, s -> h
  - "c123b vh" - so grouping into 5: "c123b" then "vh"
- Decoding `gvhg` gives `test`
- Decoding `gsvjf rxpyi ldmul cqfnk hlevi gsvoz abwlt` gives `thequickbrownfoxjumpsoverthelazydog`

So for encoding, we group into 5-character chunks separated by spaces. For decoding, we just remove spaces and decode.

Let me write the implementation.

For encoding:
1. Filter to keep only alphanumeric characters.
2. Convert to lowercase.
3. Apply Atbash transformation to letters, leave numbers unchanged.
4. Group into chunks of 5, separated by spaces.

For decoding:
1. Filter to keep only alphanumeric characters (remove spaces).
2. Convert to lowercase (though it should already be).
3. Apply Atbash transformation (same as encode since Atbash is its own inverse).

Let me write the code.

```rust
/// "Encipher" with the Atbash cipher.
pub fn encode(plain: &str) -> String {
    let mut result = String::new();
    let mut count = 0;
    for ch in plain.chars() {
        if ch.is_ascii_alphanumeric() {
            let c = ch.to_ascii_lowercase();
            let transformed = if c.is_ascii_digit() {
                c
            } else {
                b'z' - (c as u8 - b'a') as char
            };
            if count == 5 {
                result.push(' ');
                count = 0;
            }
            result.push(transformed);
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
            let transformed = if c.is_ascii_digit() {
                c
            } else {
                b'z' - (c as u8 - b'a') as char
            };
            result.push(transformed);
        }
    }
    result
}
```

Let me verify with the examples.

Encoding `test`:
- t -> 'z' - ('t' - 'a') = 'z' - 19 = 'y' - 19... wait let me compute. 'a' is 97, 't' is 116. 't' - 'a' = 19. 'z' - 19 = 122 - 19 = 103 = 'g'. Correct.
- e -> 'z' - ('e' - 'a') = 122 - 4 = 118 = 'v'. Correct.
- s -> 'z' - ('s' - 'a') = 122 - 18 = 104 = 'h'. Correct.
- t -> 'g'. Correct.
So "test" -> "gvhg". 

Encoding `x123 yes`:
- x -> 'z' - ('x' - 'a') = 122 - 23 = 99 = 'c'. Correct.
- 1 -> 1
- 2 -> 2
- 3 -> 3
- y -> 'z' - ('y' - 'a') = 122 - 24 = 98 = 'b'. Correct.
- e -> 'v'. Correct.
- s -> 'h'. Correct.
So we get "c123bvh". Group into 5: "c123b" + "vh" = "c123b vh". Correct!

Decoding `gvhg`:
- g -> 'z' - ('g' - 'a') = 122 - 6 = 116 = 't'. Correct.
- v -> 'z' - ('v' - 'a') = 122 - 21 = 101 = 'e'. Correct.
- h -> 'z' - ('h' - 'a') = 122 - 7 = 115 = 's'. Correct.
- g -> 't'. Correct.
So "gvhg" -> "test". Correct!

Great, the implementation works.

Let me finalize the code. I'll keep it clean.

Actually, I could refactor to have a helper function, but keeping it simple is fine. Let me just present the final answer.