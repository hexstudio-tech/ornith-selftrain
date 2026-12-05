Let me solve this word counting exercise in Rust.

I need to count occurrences of words in a subtitle string. Words can be separated by punctuation or whitespace, except apostrophes in contractions. Numbers are words. Case insensitive.

Let me think about the approach. I'll use a regex or manual parsing.

The challenge: words can contain letters, numbers, and apostrophes (in contractions). I need to extract word tokens.

Let me think about what constitutes a word. Looking at the example:
- "That's" is a word (with apostrophe)
- "PASSWORD 123" - "PASSWORD" and "123"
- Apostrophes around words like `'PASSWORD 123'` - the surrounding apostrophes are separators, not part of the word.

So the apostrophe is only part of a word when it's between letters (contraction). But what about numbers with apostrophes? Let me think.

Actually, the standard approach for this exercise is to use a regex that matches words consisting of alphanumeric characters and apostrophes, but the apostrophe should only be counted if it's within a word.

Let me use regex: `\b[\w']+\b` - but this might include leading/trailing apostrophes.

Actually, a common regex is: `[a-z0-9]+('[a-z0-9]+)?` after lowercasing. But this wouldn't handle all cases.

Let me think more carefully. The word definition:
- A word is a sequence of alphanumeric characters, possibly with apostrophes in between (contractions).
- Leading/trailing apostrophes are not part of the word.

Let me use regex `[\w']+` and then trim apostrophes from the ends. Actually `\w` includes `[a-zA-Z0-9_]`. Hmm, underscore. Is underscore part of a word? The problem says punctuation separates words. Underscore is punctuation. But `\w` includes underscore. Let me avoid that.

Let me use a manual approach or a careful regex.

Regex approach: match `[a-z0-9]+(?:'[a-z0-9]+)*` after converting to lowercase.

Wait, but this requires the apostrophe to be surrounded by alphanumeric on both sides. Let me check with "That's":
- "that's" matches `[a-z0-9]+(?:'[a-z0-9]+)*` → "that" + "'s" → "that's". 

For `'PASSWORD 123'`:
- The leading `'` is not matched because it's not preceded by alphanumeric.
- "password" matches.
- "123" matches.
- The trailing `'` is not matched.

Good.

But what about contractions like "don't" → "don't" matches. "you're" → "you're" matches. "I'm" → "i'm" matches.

What about possessives like "John's"? → "john's" matches. That's fine.

What about multiple apostrophes like "y'all'd've"? → "y'all'd've" matches.

Let me also consider: what about a word with apostrophe at the end like "dogs'"? Like "the dogs' house". Hmm, "dogs'" - the regex `[a-z0-9]+(?:'[a-z0-9]+)*` would match "dogs" but not the trailing apostrophe. So "dogs" would be counted. Is that correct? The apostrophe at the end is not a contraction, so it's a separator. So "dogs" is the word. That seems reasonable.

Let me use the regex crate. But wait, the Cargo.toml has no dependencies. The task says "do not add new files or new dependencies unless the task says so." So I should avoid adding the regex dependency.

Let me implement it manually without regex.

Manual approach:
1. Convert to lowercase.
2. Iterate through characters, building words.
3. A word consists of alphanumeric characters and apostrophes, but leading/trailing apostrophes are stripped.

Actually, let me think of a cleaner way. I'll iterate character by character:
- If the character is alphanumeric, it's part of a word.
- If the character is an apostrophe and the next character is alphanumeric (and there's already content), it's part of the word.
- Otherwise, it's a separator.

Let me implement:

```rust
use std::collections::HashMap;

pub fn word_count(words: &str) -> HashMap<String, u32> {
    let mut counts: HashMap<String, u32> = HashMap::new();
    let bytes = words.as_bytes();
    let mut i = 0;
    let n = bytes.len();
    
    while i < n {
        let c = bytes[i];
        // Check if this starts a word
        if c.is_ascii_alphanumeric() {
            let mut start = i;
            let mut end = i;
            i += 1;
            // Continue while alphanumeric or apostrophe followed by alphanumeric
            while i < n {
                let cur = bytes[i];
                if cur.is_ascii_alphanumeric() {
                    end = i;
                    i += 1;
                } else if cur == b'\'' && i + 1 < n && bytes[i + 1].is_ascii_alphanumeric() {
                    end = i + 1;
                    i += 2;
                } else {
                    break;
                }
            }
            let word = String::from_utf8(bytes[start..=end].to_vec()).unwrap().to_lowercase();
            *counts.entry(word).or_insert(0) += 1;
        } else {
            i += 1;
        }
    }
    
    counts
}
```

Wait, I need to handle the case where the word contains non-ASCII. The problem says subtitles use only ASCII characters. So I can use bytes safely.

But `to_lowercase()` on a byte string... I'm converting to String then calling to_lowercase(). Since it's ASCII, to_lowercase works fine.

Actually, let me reconsider. `bytes[start..=end]` gives a slice of bytes. `String::from_utf8` on that. Since all bytes are ASCII alphanumeric or apostrophe, this is valid UTF-8. Then to_lowercase().

Let me refine. Actually I can build the word directly.

Let me also double check: what about an apostrophe followed by non-alphanumeric? Like "isn't" - no that's fine. What about "can't!" → "can't" then "!" breaks. Good.

What about "o'clock" → "o'clock" matches: 'o' alnum, then "'c" apostrophe followed by 'c' alnum, then "lock". So "o'clock". Good.

Let me also handle the edge case where the string is empty.

Let me write the final version.

Actually, let me reconsider the `i += 1` inside the loop. Let me rewrite more carefully.

```rust
use std::collections::HashMap;

pub fn word_count(words: &str) -> HashMap<String, u32> {
    let mut counts: HashMap<String, u32> = HashMap::new();
    let bytes = words.as_bytes();
    let mut i = 0;
    let n = bytes.len();

    while i < n {
        let c = bytes[i];
        if c.is_ascii_alphanumeric() {
            let mut start = i;
            i += 1;
            while i < n {
                let cur = bytes[i];
                if cur.is_ascii_alphanumeric() {
                    i += 1;
                } else if cur == b'\'' && i + 1 < n && bytes[i + 1].is_ascii_alphanumeric() {
                    i += 2;
                } else {
                    break;
                }
            }
            let word = String::from_utf8_lossy(&bytes[start..i]).to_lowercase();
            *counts.entry(word).or_insert(0) += 1;
        } else {
            i += 1;
        }
    }

    counts
}
```

This is cleaner. `bytes[start..i]` is the word slice. `String::from_utf8_lossy` converts it (it's ASCII so fine). `.to_lowercase()` lowercases.

Let me trace through the example: `"That's the password: 'PASSWORD 123'!", cried the Special Agent.\nSo I fled.`

- "That's" → starts at 'T'. i moves through T,h,a,t,'(followed by s),s. So word = "That's" → "that's". Count 1.
- "the" → "the". Count 1.
- "password" → "password". Count 1.
- "PASSWORD" → "password". Count 2.
- "123" → "123". Count 1.
- "cried" → "cried". Count 1.
- "the" → "the". Count 2.
- "Special" → "special". Count 1.
- "Agent" → "agent". Count 1.
- "So" → "so". Count 1.
- "I" → "i". Count 1.
- "fled" → "fled". Count 1.

Result:
```
123: 1
agent: 1
cried: 1
fled: 1
i: 1
password: 2
so: 1
special: 1
that's: 1
the: 2
```

Matches the expected output. 

Let me double-check the apostrophe logic. The apostrophe only counts as part of a word if followed by alphanumeric. So a leading apostrophe (like in `'PASSWORD`) - the apostrophe is not alphanumeric, so it's skipped. Then "PASSWORD" starts. Good. Trailing apostrophe after "123'" - '123' then "'" - the apostrophe is followed by '"', not alphanumeric, so it's a separator. Good.

I think this solution is correct. Let me also consider using `.chars()` instead of bytes for robustness, but since it's ASCII, bytes are fine and faster. However, to be safe with the to_lowercase, let me use chars. Actually bytes is fine for ASCII.

Hmm, but there's a subtle issue. What if there's a multi-byte UTF-8 character? The problem says ASCII only, so I'll trust that. But `as_bytes()` on non-ASCII would give bytes that aren't alphanumeric, so they'd be treated as separators, which is fine.

Let me finalize.

Actually, let me reconsider whether I should use chars() to be safe. Using chars() and is_ascii_alphanumeric works too. But bytes are simpler. Let me keep bytes but make it clean.

Let me write the final solution.

I'll also add a doc comment maybe. Let me keep it simple.

Final code:

```rust
use std::collections::HashMap;

/// Count occurrences of words.
pub fn word_count(words: &str) -> HashMap<String, u32> {
    let mut counts: HashMap<String, u32> = HashMap::new();
    let bytes = words.as_bytes();
    let mut i = 0;
    let n = bytes.len();

    while i < n {
        let c = bytes[i];
        if c.is_ascii_alphanumeric() {
            let mut start = i;
            i += 1;
            while i < n {
                let cur = bytes[i];
                if cur.is_ascii_alphanumeric() {
                    i += 1;
                } else if cur == b'\'' && i + 1 < n && bytes[i + 1].is_ascii_alphanumeric() {
                    i += 2;
                } else {
                    break;
                }
            }
            let word = String::from_utf8_lossy(&bytes[start..i]).to_lowercase();
            *counts.entry(word).or_insert(0) += 1;
        } else {
            i += 1;
        }
    }

    counts
}
```

This looks good. Let me verify the Cargo.toml doesn't need changes - it doesn't, since I'm not adding dependencies.

I'll output both files.