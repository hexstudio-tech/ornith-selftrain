pub fn abbreviate(phrase: &str) -> String {
    let mut acronym = String::new();
    let mut new_word = true;

    for ch in phrase.chars() {
        if ch.is_whitespace() || ch == '-' {
            // Whitespace and hyphens separate words.
            new_word = true;
        } else if ch.is_alphanumeric() && new_word {
            // Take the first letter/number of each word and uppercase it.
            acronym.extend(ch.to_uppercase());
            new_word = false;
        }
        // Any other punctuation (apostrophes, underscores, commas, etc.) is
        // skipped without affecting the "new word" state.
    }

    acronym
}
