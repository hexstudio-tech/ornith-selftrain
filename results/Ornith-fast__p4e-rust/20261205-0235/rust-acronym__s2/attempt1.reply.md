Looking at this task, I need to:
- Split words on whitespace and hyphens
- Take the first alphanumeric character of each word
- Uppercase it
- Ignore/remove all other punctuation (but don't treat them as word separators)

Let me trace through the examples to verify my approach:
- "As Soon As Possible" → A, S, A, P → "ASAP" ✓
- "Liquid-crystal display" → hyphen splits, so L, c, d → "LCD" ✓
- "Thank George It's Friday!" → apostrophe is just removed, "It's" yields only "I" → "TGIF" ✓

```rust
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
        // Any other punctuation is simply skipped without starting a new word.
    }

    acronym
}
```

This handles all the cases:
- **Word splitting**: whitespace and hyphens reset `new_word`
- **First character**: only the first alphanumeric char of each word is captured (so `It's` → `I`, not `IS`)
- **Punctuation removal**: characters like `'`, `!`, `_` are ignored without affecting word boundaries
- **Digits**: `3D graphics` → `3G` (first char can be a number)
- **Empty input**: returns an empty `String`