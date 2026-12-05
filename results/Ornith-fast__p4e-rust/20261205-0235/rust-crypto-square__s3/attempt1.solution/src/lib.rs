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
