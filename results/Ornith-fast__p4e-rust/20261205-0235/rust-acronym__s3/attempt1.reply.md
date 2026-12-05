Looking at this task, I need to:
- Treat whitespace and hyphens as word separators
- Ignore other punctuation (don't treat as separators, just remove)
- Take the first letter of each word, uppercased

I'll use a state-machine approach tracking whether I'm currently inside a word.

src/lib.rs
```rust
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
```

This handles all the cases:
- `"As Soon As Possible"` → `ASAP` (spaces separate)
- `"Liquid-crystal display"` → `LCD` (hyphen separates)
- `"Thank George It's Friday!"` → `TGIF` (apostrophe/comma ignored, `It's` stays one word)
- `"The Road _Not_ Taken"` → `TRNT` (underscores ignored, `Not` still starts a word)