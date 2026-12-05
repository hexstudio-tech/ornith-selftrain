# Analysis

I need to convert a phrase to its acronym by:
1. Splitting on word separators (whitespace and hyphens)
2. Taking the first alphabetic character of each word
3. Uppercasing it

The key insight is that using `find(|c| c.is_alphabetic())` elegantly handles:
- Leading punctuation (skipped)
- Apostrophes like in "It's" → takes only "I" (not "IS")
- Underscores like "_Not_" → takes "N"
- Empty/punctuation-only segments → naturally skipped by `filter_map`

Let me verify against the examples:
- "As Soon As Possible" → A, S, A, P → **ASAP** ✓
- "Liquid-crystal display" → L, C, D → **LCD** ✓
- "Thank George It's Friday!" → T, G, I, F → **TGIF** ✓

# Changes

src/lib.rs
```rust
pub fn abbreviate(phrase: &str) -> String {
    phrase
        .split(|c: char| c.is_whitespace() || c == '-')
        .filter_map(|word| word.chars().find(|c| c.is_alphabetic()))
        .map(|c| c.to_ascii_uppercase())
        .collect()
}
```

Cargo.toml
```toml
[package]
name = "acronym"
version = "0.1.0"
edition = "2024"

# Not all libraries from crates.io are available in Exercism's test runner.
# The full list of available libraries is here:
# https://github.com/exercism/rust-test-runner/blob/main/local-registry/Cargo.toml
[dependencies]
```