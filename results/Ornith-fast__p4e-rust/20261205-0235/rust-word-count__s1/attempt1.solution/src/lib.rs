use std::collections::HashMap;

/// Count occurrences of words.
pub fn word_count(words: &str) -> HashMap<String, u32> {
    let mut counts: HashMap<String, u32> = HashMap::new();
    let bytes = words.as_bytes();
    let mut i = 0;
    let n = bytes.len();

    while i < n {
        let c = bytes[i];
        if c.is_ascii_alphanumeric() {
            let mut start = i;
            i += 1;
            while i < n {
                let cur = bytes[i];
                if cur.is_ascii_alphanumeric() {
                    i += 1;
                } else if cur == b'\'' && i + 1 < n && bytes[i + 1].is_ascii_alphanumeric() {
                    // Apostrophe counts as part of a word only when it's
                    // between alphanumeric characters (a contraction).
                    i += 2;
                } else {
                    break;
                }
            }
            let word = String::from_utf8_lossy(&bytes[start..i]).to_lowercase();
            *counts.entry(word).or_insert(0) += 1;
        } else {
            i += 1;
        }
    }

    counts
}
