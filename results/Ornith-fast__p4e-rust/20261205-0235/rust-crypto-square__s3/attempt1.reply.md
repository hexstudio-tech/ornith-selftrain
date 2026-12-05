Looking at this task, I need to implement the square code encryption. Let me analyze the algorithm:

1. Normalize: lowercase, strip non-alphanumeric characters
2. Compute rectangle dimensions `c` (columns) and `r` (rows)
3. Read down columns, padding missing cells with spaces
4. Join chunks with spaces

Let me verify my dimension logic with the example: length 54 → `c = ceil(√54) = 8`, `r = ceil(54/8) = 7`. The constraints `r*c ≥ len`, `c ≥ r`, `c-r ≤ 1` all hold.

Here's my implementation:

src/lib.rs
```rust
pub fn encrypt(input: &str) -> String {
    // Normalize: keep only alphanumeric characters, down-cased.
    let normalized: Vec<char> = input
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect();

    let len = normalized.len();
    if len == 0 {
        return String::new();
    }

    // Determine the number of columns: smallest c such that c*c >= len.
    // Use f64 sqrt as a starting point, then correct with integer arithmetic
    // to avoid any floating-point rounding issues.
    let mut c = (len as f64).sqrt().ceil() as usize;
    while c > 0 && (c - 1) * (c - 1) >= len {
        c -= 1;
    }
    while c * c < len {
        c += 1;
    }
    // Number of rows.
    let r = (len + c - 1) / c;

    // Read down the columns. Missing cells (beyond the message length) are
    // padded with a single trailing space, which naturally pads the last
    // `r*c - len` chunks.
    let mut chunks: Vec<String> = Vec::with_capacity(c);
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

**Verification of the example:**
- Input normalized to 54 chars → `c = 8`, `r = 7`
- Column 0 (`idx` = 0,8,16,24,32,40,48) → `"imtgdvs"`
- Column 6 (`idx` = 6,14,22,30,38,46,54) → `54 ≥ 54` so last char is space → `"aohghn "`
- Column 7 (`idx` = 7,15,23,31,39,47,55) → `55 ≥ 54` so last char is space → `"sseoau "`
- Joined: `"imtgdvs fearwer mayoogo anouuio ntnnlvt wttddes aohghn  sseoau "` ✓

The padding logic works because all "missing" cells (there are `r*c - len` of them) fall in the last row, so each of the last `n` columns gets exactly one trailing space.

Cargo.toml requires no changes (no new dependencies needed), so I've left it unchanged.