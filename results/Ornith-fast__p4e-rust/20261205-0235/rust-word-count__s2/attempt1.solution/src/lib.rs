use std::collections::HashMap;

/// Count occurrences of words.
pub fn word_count(words: &str) -> HashMap<String, u32> {
    let mut counts: HashMap<String, u32> = HashMap::new();
    let mut current = String::new();

    let mut chars = words.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_ascii_alphanumeric() {
            // Part of a word.
            current.push(c);
        } else if c == '\'' && !current.is_empty() && chars.peek().map_or(false, |&next| next.is_ascii_alphanumeric()) {
            // Apostrophe inside a contraction (between word characters) — keep it.
            current.push(c);
        } else if !current.is_empty() {
            // Separator reached — finalize the accumulated word.
            let word = std::mem::take(&mut current);
            *counts.entry(word.to_lowercase()).or_insert(0) += 1;
        }
    }

    // Finalize any trailing word.
    if !current.is_empty() {
        let word = std::mem::take(&mut current);
        *counts.entry(word.to_lowercase()).or_insert(0) += 1;
    }

    counts
}
