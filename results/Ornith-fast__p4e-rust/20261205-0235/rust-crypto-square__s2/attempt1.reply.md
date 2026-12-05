Looking at this task, I need to:
1. Normalize the input (remove non-alphanumeric, downcase)
2. Compute rectangle dimensions `c` (columns) and `r` (rows)
3. Read down columns, padding with spaces where needed
4. Join chunks with spaces

Let me trace through the algorithm to verify: for length 54, `c = ceil(sqrt(54)) = 8`, `r = ceil(54/8) = 7`. Reading down columns with padding gives the expected output.

src/lib.rs
```rust
pub fn encrypt(input: &str) -> String {
    // Normalize: keep only alphanumeric characters, downcase.
    let normalized: Vec<char> = input
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect();

    let len = normalized.len();
    if len == 0 {
        return String::new();
    }

    // Determine rectangle dimensions.
    // c = smallest integer with c*c >= len
    let c = (len as f64).sqrt().ceil() as usize;
    // r = ceil(len / c)
    let r = (len as f64 / c as f64).ceil() as usize;

    // Read down the columns, padding missing cells with a trailing space.
    let mut chunks = Vec::with_capacity(c);
    for col in 0..c {
        let mut chunk = String::with_capacity(r);
        for row in 0..r {
            let idx = row * c + col;
            if idx < len {
                chunk.push(normalized[idx]);
            } else {
                chunk.push(' ');
            }
        }
        chunks.push(chunk);
    }

    chunks.join(" ")
}
```

The key logic:
- **Normalization**: filters to alphanumeric chars and lowercases them.
- **Dimensions**: `c = ceil(sqrt(len))` guarantees `c² ≥ len`, and `r = ceil(len/c)` satisfies all constraints (`r*c ≥ len`, `c ≥ r`, `c - r ≤ 1`).
- **Column reading**: iterating `col` outer and `row` inner reads down columns. When `row*c + col ≥ len`, the cell is beyond the message, so a space is appended — this naturally pads exactly the last `n = r*c - len` chunks with a single trailing space.
- **Empty input** returns an empty string (no chunks to join).