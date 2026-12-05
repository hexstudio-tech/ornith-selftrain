The `camelcase` test expects `"HyperText Markup Language"` → `"HTML"`. My current code treats each whitespace/hyphen-separated token as a single word and only takes its first letter, so "HyperText" yields only "H". I need to also split on camelCase boundaries (a lowercase letter followed by an uppercase letter within the same word).

src/lib.rs
```rust
pub fn abbreviate(phrase: &str) -> String {
    let mut acronym = String::new();
    let mut in_word = false;
    let mut prev_char: Option<char> = None;

    for ch in phrase.chars() {
        if ch.is_whitespace() || ch == '-' {
            // Whitespace and hyphens separate words.
            in_word = false;
        } else if ch.is_alphabetic() {
            // A new word starts at the beginning of a token, or at a camelCase
            // boundary where a lowercase letter is followed by an uppercase one.
            let new_word = if !in_word {
                true
            } else {
                matches!(prev_char, Some(c) if c.is_lowercase() && ch.is_uppercase())
            };
            if new_word {
                acronym.push(ch.to_ascii_uppercase());
                in_word = true;
            }
            prev_char = Some(ch);
        }
        // Any other punctuation is simply ignored and does not break a word.
    }

    acronym
}
```