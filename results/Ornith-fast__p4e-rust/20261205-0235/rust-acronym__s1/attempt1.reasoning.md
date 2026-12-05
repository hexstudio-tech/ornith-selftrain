Let me analyze this task. I need to convert a phrase to its acronym.

The rules:
- Hyphens are word separators (like whitespace)
- All other punctuation can be removed from the input
- Take the first letter of each word, uppercase it

Let me think about the examples:
- "As Soon As Possible" -> ASAP
- "Liquid-crystal display" -> LCD
- "Thank George It's Friday!" -> TGIF

Let me think about edge cases. The apostrophe in "It's" - the word "It's" should contribute "I" only, not "IS". So when we split by word separators (whitespace and hyphens), "It's" is one word, and we take the first letter "I".

Wait, but the instruction says "all other punctuation can be removed from the input". So "It's" becomes "Its" after removing punctuation, then first letter is "I". That works.

Let me think about the approach:
1. Split the phrase into words. Words are separated by whitespace or hyphens.
2. For each word, remove punctuation (or just take the first alphabetic character).
3. Take the first letter of each word, uppercase it.

Actually, let me be careful. The first letter should be an alphabetic character. Let me use a robust approach.

Let me think about using `split` with a custom predicate. I can split on characters that are whitespace or hyphens.

```rust
pub fn abbreviate(phrase: &str) -> String {
    phrase
        .split(|c: char| c.is_whitespace() || c == '-')
        .filter(|word| !word.is_empty())
        .filter_map(|word| word.chars().find(|c| c.is_alphabetic()))
        .map(|c| c.to_ascii_uppercase())
        .collect()
}
```

Wait, but there's a subtlety. Consider "It's". If I split on whitespace and hyphens, "It's" is a single word. Then I find the first alphabetic character which is "I". Good.

But what about words with leading punctuation? Like "-word"? The filter for non-empty handles empty strings, but "-word" would still be processed. Actually, let me reconsider.

Let me think about the "remove punctuation" approach more carefully. The instruction says punctuation can be removed. So maybe I should first remove all punctuation except hyphens (which become separators), then split.

Actually, let me reconsider. Consider an input like "Something - Else". Splitting on whitespace and hyphen gives ["Something ", " ", " Else"]. After trimming... well, my filter for empty won't catch " " (whitespace). But then `chars().find(is_alphabetic)` would skip whitespace and find the first letter. So " " would yield nothing. Good.

Wait, but actually let me reconsider the apostrophe case. What if there's a case where the apostrophe should be treated as a separator? Looking at "Thank George It's Friday!" -> TGIF. So "It's" contributes only "I". So apostrophe is NOT a separator. Good, my approach handles this correctly.

Let me double check with the examples:

1. "As Soon As Possible"
   - Split on whitespace: ["As", "Soon", "As", "Possible"]
   - First alphabetic: A, S, A, P
   - Uppercase: A, S, A, P
   - Result: ASAP ✓

2. "Liquid-crystal display"
   - Split on hyphen and whitespace: ["Liquid", "crystal", "display"]
   - First alphabetic: L, c, d
   - Uppercase: L, C, D
   - Result: LCD ✓

3. "Thank George It's Friday!"
   - Split on whitespace: ["Thank", "George", "It's", "Friday!"]
   - First alphabetic: T, G, I, F
   - Uppercase: T, G, I, F
   - Result: TGIF ✓

Great, my approach works.

Let me also consider the edge case where the phrase might have leading/trailing whitespace or be empty. The filter for empty and the find for alphabetic handle these.

Let me also think about whether there might be tests with numbers. Like "First In, First Out" -> FIFO. The comma is removed. "First In, First Out" split on whitespace: ["First", "In,", "First", "Out"]. First alphabetic of "In," is "I". Good.

Actually, wait. There's a well-known test in the acronym exercise: "First In, First Out" -> FIFO. And "GNU Image Manipulation Program" -> GIMP. These work with my approach.

There's also a tricky test: "Complementary metal-oxide semiconductor" -> CMOS. Split on whitespace and hyphen: ["Complementary", "metal", "oxide", "semiconductor"]. First letters: C, m, o, s -> C, M, O, S -> CMOS ✓.

There's a test with underscores sometimes: "Rolling On The Floor Laughing" -> ROTFL. And there might be a test where underscores are treated as... hmm, actually in some versions of this exercise, underscores are treated as whitespace. Let me think.

Actually, in the standard Exercism acronym exercise, there's a test:
"Halley's Comet" -> HC
"The Road _Not_ Taken" -> TNT

Wait, for "The Road _Not_ Taken", underscores... If I don't treat underscore as a separator, then "_Not_" is a word, and the first alphabetic character is "N". So it still works! Because I'm finding the first alphabetic character, skipping the underscore.

Let me verify: "The Road _Not_ Taken" split on whitespace: ["The", "Road", "_Not_", "Taken"]. First alphabetic: T, R, N, T -> TNT ✓.

So my approach of finding the first alphabetic character handles underscores gracefully.

But wait, what if there's a word that's entirely punctuation or starts with punctuation that we want to skip? My find handles that.

Hmm, but there's a subtle issue. What about a word like "_Not_"? The first alphabetic is "N". But what if the intended behavior treats underscore as a separator, making "Not" a word? Either way, the result is "N". So it's fine.

Let me reconsider though. There's a potential issue with the "remove punctuation" interpretation. Let me re-read: "Punctuation is handled as follows: hyphens are word separators (like whitespace); all other punctuation can be removed from the input."

So the approach is:
1. Replace hyphens with whitespace (word separators).
2. Remove all other punctuation.
3. Split on whitespace.
4. Take first letter of each word.

My approach of splitting on whitespace and hyphens, then finding the first alphabetic character, is equivalent and handles edge cases well.

Actually, let me reconsider one more time. Consider "It's". After removing punctuation, it becomes "Its". First letter "I". My approach: find first alphabetic in "It's" is "I". Same result.

But consider a hypothetical "don't". Removing punctuation -> "dont". First letter "d". My approach: first alphabetic "d". Same.

OK here's a trickier one. What if punctuation removal changes which word a letter belongs to? Like "a-b" where... no, hyphens are separators, so that's "a" and "b".

What about "word1 word2"? First alphabetic of "word1" is "w". Fine.

I think my approach is robust. Let me finalize.

Actually, let me reconsider whether I should use `is_alphabetic` or just take the first char. The issue is if a word starts with punctuation. For example, if input is " - thing" ... hmm. Let me think about "Something - Else". Split on whitespace/hyphen: ["Something", "", " Else"]. The empty string is filtered out. " Else" has leading whitespace, but find skips it and gets "E". Good.

Let me also handle the case where the whole thing might have weird characters. I think `is_alphabetic` is the safest for finding the first letter.

Actually, let me reconsider. Should I use `is_alphabetic()` or `is_ascii_alphabetic()`? The problem uses ASCII mostly, but `is_alphabetic()` handles Unicode too. Let me use `is_alphabetic()` for robustness. And `to_uppercase()` vs `to_ascii_uppercase()`. For Unicode, `to_uppercase()` returns an iterator. Let me use `to_ascii_uppercase()` since acronym letters are typically ASCII, but to be safe with Unicode I might want `to_uppercase().collect::<String>()`. Hmm.

Let me keep it simple with ASCII since the test cases are ASCII. Actually, let me use a more general approach.

Let me write:

```rust
pub fn abbreviate(phrase: &str) -> String {
    phrase
        .split(|c: char| c.is_whitespace() || c == '-')
        .filter(|word| word.chars().any(|c| c.is_alphabetic()))
        .filter_map(|word| word.chars().find(|c| c.is_alphabetic()))
        .flat_map(|c| c.to_uppercase())
        .collect()
}
```

Hmm, `to_uppercase()` returns an iterator, so `flat_map` works. But this might over-complicate. Let me just use `to_ascii_uppercase()` for simplicity since the tests are ASCII.

Actually, let me reconsider the filter. `filter(|word| word.chars().any(|c| c.is_alphabetic()))` - this filters out words that have no alphabetic characters. This handles empty strings and strings of only punctuation. Then `filter_map` finds the first alphabetic character.

Actually, the `filter` is somewhat redundant with `filter_map` since `filter_map` with `find` returns `None` for words with no alphabetic chars. But it doesn't hurt. Let me simplify by removing the filter:

```rust
pub fn abbreviate(phrase: &str) -> String {
    phrase
        .split(|c: char| c.is_whitespace() || c == '-')
        .filter_map(|word| word.chars().find(|c| c.is_alphabetic()))
        .map(|c| c.to_ascii_uppercase())
        .collect()
}
```

This is clean. `filter_map` returns `None` for words without alphabetic chars, so empty strings are naturally skipped.

Let me verify once more with all examples. Looks good.

Let me finalize the code.

```rust
pub fn abbreviate(phrase: &str) -> String {
    phrase
        .split(|c: char| c.is_whitespace() || c == '-')
        .filter_map(|word| word.chars().find(|c| c.is_alphabetic()))
        .map(|c| c.to_ascii_uppercase())
        .collect()
}
```

This should work. Let me write out the file.

I only need to change src/lib.rs. The Cargo.toml doesn't need changes.

Let me present the complete content of src/lib.rs.