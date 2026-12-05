The task is to compute a Scrabble score by summing the values of letters. Let me implement the `score` function in `src/lib.rs`.

Let me write the implementation.

I'll use a match statement to look up each letter's value, handling both uppercase and lowercase.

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

This looks good. Let me verify with "cabbage":
- C = 3
- A = 1
- B = 3
- B = 3
- A = 1
- G = 2
- E = 1
Total = 14 ✓

The function returns u64 and sum() of u64 values works. The match arms return integer literals which will be inferred as u64.

Let me write out the complete file.