Looking at this task, I need to:

1. Fix the lifetime signature so the returned `HashSet<&'a str>` references are valid (both the slice and its `&str` elements must live as long as `'a`).
2. Implement the anagram logic: compare case-insensitively, exclude identical words, and check character multiset equality via sorting.

Let me verify my logic against the example:
- `"stone"` → equals target (case-insensitive) → skipped
- `"tones"` → sorted `"enost"` == target sorted `"enost"` → ✓
- `"banana"` → sorted `"aaabnn"` ≠ → ✗
- `"tons"` → sorted `"nost"` ≠ → ✗
- `"notes"` → sorted `"enost"` == → ✓
- `"Seton"` → lowercased `"seton"`, sorted `"enost"` == → ✓

Result: `{"tones", "notes", "Seton"}` ✓

src/lib.rs
```rust
use std::collections::HashSet;

pub fn anagrams_for<'a>(word: &str, possible_anagrams: &'a [&'a str]) -> HashSet<&'a str> {
    let word_lower = word.to_lowercase();
    let mut word_sorted: Vec<char> = word_lower.chars().collect();
    word_sorted.sort();

    possible_anagrams
        .iter()
        .filter(|&&candidate| {
            let candidate_lower = candidate.to_lowercase();
            // A word is not its own anagram (case-insensitive comparison).
            if candidate_lower == word_lower {
                return false;
            }
            let mut candidate_sorted: Vec<char> = candidate_lower.chars().collect();
            candidate_sorted.sort();
            candidate_sorted == word_sorted
        })
        .copied()
        .collect()
}
```