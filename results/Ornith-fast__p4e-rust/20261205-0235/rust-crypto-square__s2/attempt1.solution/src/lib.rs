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
