pub fn abbreviate(phrase: &str) -> String {
    let mut acronym = String::new();
    let mut in_word = false;

    for ch in phrase.chars() {
        if ch.is_whitespace() || ch == '-' {
            // Whitespace and hyphens separate words.
            in_word = false;
        } else if ch.is_alphabetic() {
            // Start of a new word: take its first (uppercased) letter.
            if !in_word {
                acronym.push(ch.to_ascii_uppercase());
                in_word = true;
            }
        }
        // Any other punctuation is simply ignored and does not break a word.
    }

    acronym
}
