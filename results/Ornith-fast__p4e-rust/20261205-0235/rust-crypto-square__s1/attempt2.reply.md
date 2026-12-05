The tests are failing because they're still showing the `todo!()` message (pointing to `src/lib.rs:2:5`), which means my implementation wasn't actually applied to the file. Let me provide the corrected implementation.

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