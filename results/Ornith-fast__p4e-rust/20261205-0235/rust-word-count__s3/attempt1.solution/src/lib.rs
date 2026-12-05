use std::collections::HashMap;

/// Count occurrences of words.
pub fn word_count(words: &str) -> HashMap<String, u32> {
    let mut counts: HashMap<String, u32> = HashMap::new();
    let mut current_word = String::new();

    let mut chars = words.chars().peekable();

    while let Some(c) = chars.next() {
        let next_is_alnum = chars.peek().map_or(false, |&nc| nc.is_alphanumeric());

        if c.is_alphanumeric() {
            current_word.push(c.to_ascii_lowercase());
        } else if c == '\'' && !current_word.is_empty() && next_is_alnum {
            // Keep apostrophes that connect two alphanumeric characters
            // (e.g. "that's", "you're"), but treat standalone quotes as separators.
            current_word.push(c);
        } else if !current_word.is_empty() {
            let word = std::mem::take(&mut current_word);
            *counts.entry(word).or_insert(0) += 1;
        }
    }

    if !current_word.is_empty() {
        let word = std::mem::take(&mut current_word);
        *counts.entry(word).or_insert(0) += 1;
    }

    counts
}
