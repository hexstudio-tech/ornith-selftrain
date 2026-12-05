Looking at this problem, I need to:
1. Normalize the input (lowercase, remove non-alphanumerics)
2. Compute rectangle dimensions `r` (rows) and `c` (columns)
3. Read down columns to form the cipher
4. Output in `c` chunks of `r` length, space-separated, with trailing-space padding

Let me verify my approach with the example: 54 chars → `c = ceil(sqrt(54)) = 8`, `r = ceil(54/8) = 7`, which matches.

```rust
src/lib.rs
```
```rust
pub fn encrypt(input: &str) -> String {
    // Normalize: keep only alphanumeric characters, down-cased
    let normalized: Vec<char> = input
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect();

    let len = normalized.len();
    if len == 0 {
        return String::new();
    }

    // Find the smallest c such that c*c >= len (i.e., c = ceil(sqrt(len)))
    let mut c = (len as f64).sqrt() as usize;
    while c * c < len {
        c += 1;
    }
    // Number of rows needed
    let r = (len + c - 1) / c; // ceil division

    // Build the coded message by reading down each column
    let mut chunks: Vec<String> = Vec::with_capacity(c);
    for col in 0..c {
        let mut chunk = String::with_capacity(r);
        for row in 0..r {
            let idx = row * c + col;
            if idx < len {
                chunk.push(normalized[idx]);
            } else {
                // Pad with a trailing space for the incomplete rectangle
                chunk.push(' ');
            }
        }
        chunks.push(chunk);
    }

    chunks.join(" ")
}
```

**How it works:**

- **Normalization:** Filter to ASCII alphanumerics and down-case, collecting into a `Vec<char>` for easy indexing.
- **Dimensions:** `c` is the smallest integer with `c*c >= len` (computed via `sqrt` with an integer correction loop to avoid float precision issues). Then `r = ceil(len/c)`. This guarantees `c >= r` and `c - r <= 1`.
- **Encoding:** For each column `col` (0 to c-1), walk down the rows, pulling character `row*c + col` from the normalized text. When the index exceeds the message length, push a space (padding).
- **Output:** Join the `c` chunks with spaces.

**Verification with the example:** "ifmanwasmeanttostayonthegroundgodwouldhavegivenusroots" (54 chars) gives `c=8`, `r=7`, producing `"imtgdvs fearwer mayoogo anouuio ntnnlvt wttddes aohghn  sseoau "` — matching the expected output, including the two trailing-space-padded chunks.