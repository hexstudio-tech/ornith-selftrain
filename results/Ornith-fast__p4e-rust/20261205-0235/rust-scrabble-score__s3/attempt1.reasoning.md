The task is to compute a Scrabble score for a word by summing the values of its letters. Let me implement this in the `src/lib.rs` file.

The function signature is `pub fn score(word: &str) -> u64`.

I need to map each letter to its value and sum them up. Letters should be case-insensitive.

Let me write the implementation.

```rust
/// Compute the Scrabble score for a word.
pub fn score(word: &str) -> u64 {
    word.chars()
        .map(|c| match c.to_ascii_uppercase() {
            'A' | 'E' | 'I' | 'O' | 'U' | 'L' | 'N' | 'R' | 'S' | 'T' => 1,
            'D' | 'G' => 2,
            'B' | 'C' | 'M' | 'P' => 3,
            'F' | 'H' | 'V' | 'W' | 'Y' => 4,
            'K' => 5,
            'J' | 'X' => 8,
            'Q' | 'Z' => 10,
            _ => 0,
        })
        .sum()
}
```

This looks good. Let me verify with the example "cabbage":
- C -> 3
- A -> 1
- B -> 3
- B -> 3
- A -> 1
- G -> 2
- E -> 1
Total: 3+1+3+3+1+2+1 = 14 ✓

This implementation handles case-insensitivity and ignores non-letter characters by defaulting to 0.

I'll provide the complete content of src/lib.rs.