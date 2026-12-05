## Analysis

The main issue is the lifetime mismatch. The returned `HashSet<&'a str>` holds references that could come from `possible_anagrams`, but the `word: &str` parameter uses a different (anonymous) lifetime. To make the lifetime work out, `word` should also be annotated with `'a`.

The logic:
- Compare case-insensitively using `.to_lowercase()` (which is Unicode-aware).
- A word is never its own anagram (case-insensitive equality check).
- Two words are anagrams iff their sorted lowercase characters match.

## Solution

src/lib.rs
```rust
use std::collections::HashSet;

pub fn anagrams_for<'a>(word: &'a str, possible_anagrams: &[&'a str]) -> HashSet<&'a str> {
    let word_lower = word.to_lowercase();
    let mut word_sorted: Vec<char> = word_lower.chars().collect();
    word_sorted.sort_unstable();

    possible_anagrams
        .iter()
        .filter(|&&candidate| {
            let candidate_lower = candidate.to_lowercase();
            // A word is not its own anagram.
            if candidate_lower == word_lower {
                return false;
            }
            // An anagram has the same multiset of (lowercased) characters.
            let mut candidate_sorted: Vec<char> = candidate_lower.chars().collect();
            candidate_sorted.sort_unstable();
            candidate_sorted == word_sorted
        })
        .copied()
        .collect()
}
```