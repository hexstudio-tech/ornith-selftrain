Let me analyze this task. I need to count word occurrences in a subtitle string.

Key requirements:
1. Words can be separated by any punctuation or whitespace
2. The only punctuation that doesn't separate words is the apostrophe in contractions
3. Numbers are words
4. Case insensitive
5. Return a HashMap<String, u32> mapping word to count

Let me think about how to implement this in Rust.

The approach:
- Iterate through the string, extracting words
- A word is a sequence of alphanumeric characters, possibly with apostrophes in the middle (contractions)
- Need to handle apostrophes carefully - they should only be kept if they're within a contraction (i.e., surrounded by word characters)

Let me think about the example:
`"That's the password: 'PASSWORD 123'!", cried the Special Agent.\nSo I fled.`

- `That's` -> `that's` (apostrophe within word kept)
- `the` -> `the`
- `password` -> `password`
- `'PASSWORD 123'` -> `password`, `123` (leading/trailing apostrophes removed)
- `cried` -> `cried`
- `the` -> `the`
- `Special` -> `special`
- `Agent.` -> `agent`
- `So` -> `so`
- `I` -> `i`
- `fled` -> `fled`

So the apostrophe handling: an apostrophe should be part of a word only if it's between two word characters. Leading and trailing apostrophes are separators.

Let me write a function that extracts words. I'll iterate through the characters and build up words.

Approach using a manual state machine:
- Iterate through chars
- If char is alphanumeric, add to current word
- If char is apostrophe and current word is non-empty and next char is alphanumeric, add apostrophe to current word
- Otherwise, if current word is non-empty, finalize it (lowercase it) and reset

Let me write this:

```rust
use std::collections::HashMap;

/// Count occurrences of words.
pub fn word_count(words: &str) -> HashMap<String, u32> {
    let mut counts: HashMap<String, u32> = HashMap::new();
    let mut current = String::new();
    
    let mut chars = words.chars().peekable();
    
    while let Some(c) = chars.next() {
        if c.is_ascii_alphanumeric() {
            current.push(c);
        } else if c == '\'' {
            // Check if this apostrophe is within a contraction
            // It should be kept only if current word is non-empty and next char is alphanumeric
            if !current.is_empty() {
                if let Some(&next) = chars.peek() {
                    if next.is_ascii_alphanumeric() {
                        current.push(c);
                        continue;
                    }
                }
            }
            // Otherwise treat as separator
        }
        // If we hit a separator and current word is non-empty, finalize it
        if !current.is_empty() {
            *counts.entry(current.clone().to_lowercase()).or_insert(0) += 1;
            current.clear();
        }
    }
    
    // Don't forget the last word
    if !current.is_empty() {
        *counts.entry(current.clone().to_lowercase()).or_insert(0) += 1;
    }
    
    counts
}
```

Wait, I need to be careful about the apostrophe logic. Let me reconsider.

For `That's`:
- `T` -> current = "T"
- `h` -> current = "Th"
- `a` -> current = "Tha"
- `t` -> current = "That"
- `'` -> current is non-empty, next char is `s` which is alphanumeric, so push apostrophe: current = "That'"
- `s` -> current = "That's"
- ` ` -> separator, finalize "That's" -> "that's" ✓

For `'PASSWORD`:
- `'` -> current is empty, so treat as separator (don't push)
- `P` -> current = "P"
- ... -> current = "PASSWORD"
- ` ` -> finalize "PASSWORD" -> "password" ✓

This looks correct.

But wait, there's a subtle issue with the apostrophe at the end. Consider `123'`:
- `1` -> current = "1"
- `2` -> current = "12"
- `3` -> current = "123"
- `'` -> current is non-empty, next char is `!` which is not alphanumeric, so don't push. Then finalize... 

Wait, but in my code, when I hit the apostrophe and don't push it, I fall through to the finalize logic. Let me re-examine.

Actually, in my code structure, after the `else if c == '\''` block, there's the finalize logic. So when apostrophe is not pushed, current remains "123", and then we finalize it. That's correct.

But wait, there's a bug. When c is an apostrophe that we push, we do `continue`, so we skip the finalize logic. Good.

When c is an apostrophe that we don't push (because current is empty or next isn't alphanumeric), current might be empty or non-empty. If non-empty (like "123"), we finalize. If empty, we skip. Good.

Let me trace `'PASSWORD 123'!`:
- `'` -> current empty, separator, current stays empty
- `P` -> current = "P"
- `A`, `S`, `S`, `W`, `O`, `R`, `D` -> current = "PASSWORD"
- ` ` -> separator, finalize "password", current empty
- `1` -> current = "1"
- `2` -> current = "12"
- `3` -> current = "123"
- `'` -> current non-empty, next char is `!` not alphanumeric, don't push, finalize "123"
- `!` -> separator, current empty
- `"` -> separator

Great, that works.

Hmm, but there's a subtle issue. What about something like `don't`? 
- `d`, `o`, `n` -> current = "don"
- `'` -> current non-empty, next is `t` alphanumeric, push apostrophe, current = "don't"
- `t` -> current = "dont"... wait, current = "don't" then `t` -> "don't" + "t" = "don't"? 

Wait no. current = "don't", then next char `t` pushes to make "don'tt"? No wait.

Let me re-trace `don't`:
- `d` -> current = "d"
- `o` -> current = "do"
- `n` -> current = "don"
- `'` -> current non-empty, next is `t` alphanumeric, push apostrophe -> current = "don'"
- `t` -> current = "don't"... wait, current was "don'", then push `t` -> "don't"? 

Hmm, "don'" + "t" = "don't". Yes that's right. The apostrophe is in the middle.

OK so the logic works.

Now, let me also consider: what about non-ASCII? The problem says subtitles use only ASCII characters. So I can use `is_ascii_alphanumeric()`. But actually, to be safe, maybe I should use `is_alphanumeric()` which handles unicode too. But the problem says ASCII only, so either works. Let me use `is_ascii_alphanumeric()` to be precise, or maybe just `is_alphanumeric()`. 

Actually, let me reconsider. The word "is_word_char" - should I use alphanumeric only? What about underscores? The problem says "Words can be separated by any form of punctuation". Underscore is punctuation, so it separates words. So I should only treat alphanumeric as word characters. Good.

Let me also think about whether I should handle the apostrophe differently. The problem says "The only punctuation that does not separate words is the apostrophe in contractions." So apostrophes in contractions don't separate. My logic handles this by keeping the apostrophe if it's between word characters.

Let me refine the code a bit. Actually, I think using `chars().peekable()` is clean.

Let me also double check the `current.clone().to_lowercase()`. Since current only contains ASCII alphanumeric and apostrophes, `to_lowercase()` will work fine for ASCII.

Actually, I could avoid the clone by using `std::mem::take`:

```rust
let word = std::mem::take(&mut current);
*counts.entry(word.to_lowercase()).or_insert(0) += 1;
```

This is cleaner.

Let me also think about edge cases:
- Empty string -> returns empty HashMap
- String with only punctuation -> returns empty HashMap

Let me also consider: should I handle the case where the string ends with a word? Yes, I have the final check.

Let me write the final version:

```rust
use std::collections::HashMap;

/// Count occurrences of words.
pub fn word_count(words: &str) -> HashMap<String, u32> {
    let mut counts: HashMap<String, u32> = HashMap::new();
    let mut current = String::new();

    let mut chars = words.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_ascii_alphanumeric() {
            current.push(c);
        } else if c == '\'' && !current.is_empty() && chars.peek().map_or(false, |&next| next.is_ascii_alphanumeric()) {
            current.push(c);
        } else if !current.is_empty() {
            let word = std::mem::take(&mut current);
            *counts.entry(word.to_lowercase()).or_insert(0) += 1;
        }
    }

    if !current.is_empty() {
        let word = std::mem::take(&mut current);
        *counts.entry(word.to_lowercase()).or_insert(0) += 1;
    }

    counts
}
```

This looks good. Let me trace through the example once more to be sure.

`"That's the password: 'PASSWORD 123'!", cried the Special Agent.\nSo I fled.`

- `"` -> separator, current empty
- `T` -> current = "T"
- `h` -> "Th"
- `a` -> "Tha"
- `t` -> "That"
- `'` -> current non-empty, next is `s` alphanumeric -> push -> "That'"
- `s` -> "That's"
- ` ` -> finalize "That's" -> "that's", count that's = 1
- `t` -> "t"
- `h` -> "th"
- `e` -> "the"
- ` ` -> finalize "the", count the = 1
- `p` -> "p"
- ... -> "password"
- `:` -> finalize "password", count password = 1
- ` ` -> current empty
- `'` -> current empty, separator
- `P` -> "P"
- ... -> "PASSWORD"
- ` ` -> finalize "password", count password = 2
- `1` -> "1"
- `2` -> "12"
- `3` -> "123"
- `'` -> current non-empty, next is `!` not alphanumeric -> don't push -> finalize "123", count 123 = 1
- `!` -> current empty
- `"` -> current empty
- `,` -> current empty
- ` ` -> current empty
- `c` -> "c"
- ... -> "cried"
- ` ` -> finalize "cried", count cried = 1
- ` ` -> current empty
- `t` -> "t"
- `h` -> "th"
- `e` -> "the"
- ` ` -> finalize "the", count the = 2
- `S` -> "S"
- ... -> "Special"
- ` ` -> finalize "special", count special = 1
- `A` -> "A"
- ... -> "Agent"
- `.` -> finalize "agent", count agent = 1
- `\n` -> current empty
- `S` -> "S"
- `o` -> "So"
- ` ` -> finalize "so", count so = 1
- ` ` -> current empty
- `I` -> "I"
- ` ` -> finalize "i", count i = 1
- ` ` -> current empty
- `f` -> "f"
- ... -> "fled"
- `.` -> finalize "fled", count fled = 1
- End -> current empty

Final counts:
- that's: 1
- the: 2
- password: 2
- 123: 1
- cried: 1
- special: 1
- agent: 1
- so: 1
- i: 1
- fled: 1

This matches the expected output! 

Let me double-check the expected:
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

Yes, matches perfectly.

Now let me also think about whether there might be issues with the apostrophe logic in some edge cases.

Consider a word like `o'clock`:
- `o` -> "o"
- `'` -> current non-empty, next is `c` alphanumeric -> push -> "o'"
- `c` -> "o'c"
- ... -> "o'clock"
- finalize -> "o'clock" ✓

Consider `y'all`:
- `y` -> "y"
- `'` -> next is `a` alphanumeric -> push -> "y'"
- `a` -> "y'a"
- `l` -> "y'al"
- `l` -> "y'all"
- -> "y'all" ✓

Consider a possessive like `John's`:
- `J`, `o`, `h`, `n` -> "John"
- `'` -> next is `s` alphanumeric -> push -> "John'"
- `s` -> "John's"
- -> "john's" ✓

Good.

What about multiple apostrophes? Like `rock'n'roll`:
- `r`, `o`, `c`, `k` -> "rock"
- `'` -> next is `n` alphanumeric -> push -> "rock'"
- `n` -> "rock'n"
- `'` -> current non-empty, next is `r` alphanumeric -> push -> "rock'n'"
- `r` -> "rock'n'r"
- `o` -> "rock'n'ro"
- `l` -> "rock'n'rol"
- `l` -> "rock'n'roll"
- -> "rock'n'roll" ✓

Great, that works.

Now, one more consideration. The problem says "Words can be separated by any form of punctuation". So apostrophes that are NOT in contractions should separate. But my logic keeps apostrophes that are between word characters. What about an apostrophe at the boundary like `word'word`? That would be treated as one word `word'word`. Is that correct? 

Hmm, the problem says "The only punctuation that does not separate words is the apostrophe in contractions." So an apostrophe in a contraction doesn't separate. `word'word` could be considered a contraction-like thing. I think keeping it as one word is reasonable and matches typical behavior. Actually, most word-count implementations treat apostrophes within words as part of the word. Let me keep this behavior.

Actually, wait. Let me reconsider. There's a subtlety. Consider `'tis` (contraction). 
- `'` -> current empty, separator
- `t` -> "t"
- `i` -> "ti"
- `s` -> "tis"
- -> "tis"

Hmm, but `'tis` should probably be `tis`. That works with my logic.

What about something like `it's`? 
- `i` -> "i"
- `t` -> "it"
- `'` -> next is `s` -> push -> "it'"
- `s` -> "it's"
- -> "it's" ✓

Good.

I think my implementation is solid. Let me also make sure I handle the `peekable` correctly. `chars.peek()` returns `Option<&char>`. So `chars.peek().map_or(false, |&next| next.is_ascii_alphanumeric())` correctly extracts the char and checks.

Actually, I realize there might be a simpler and more idiomatic way using regex, but the problem says not to add new dependencies. So I'll stick with the manual approach.

Let me also consider using `split` and filtering, but the apostrophe handling makes it tricky. The manual approach is cleaner.

Actually, let me reconsider using a regex-free approach with `chars()` and a helper. My current approach is good.

Let me finalize the code.

Actually, I want to reconsider one thing. The `is_ascii_alphanumeric` check. Should I use `is_alphanumeric` instead? The problem states ASCII only, so `is_ascii_alphanumeric` is fine and arguably more correct given the constraint. But to be safe against any edge cases, let me think... No, ASCII only is guaranteed, so `is_ascii_alphanumeric` is fine.

Hmm, but actually there's a subtle thing. What if there are accented characters? The problem says ASCII only, so no accented characters. Good.

Let me write the final solution.

Actually, let me reconsider the structure once more. I want to make sure the finalize logic is clean. Let me use a helper closure or just inline it. Inline is fine.

Final code:

```rust
use std::collections::HashMap;

/// Count occurrences of words.
pub fn word_count(words: &str) -> HashMap<String, u32> {
    let mut counts: HashMap<String, u32> = HashMap::new();
    let mut current = String::new();

    let mut chars = words.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_ascii_alphanumeric() {
            current.push(c);
        } else if c == '\'' && !current.is_empty() && chars.peek().map_or(false, |&next| next.is_ascii_alphanumeric()) {
            current.push(c);
        } else if !current.is_empty() {
            let word = std::mem::take(&mut current);
            *counts.entry(word.to_lowercase()).or_insert(0) += 1;
        }
    }

    if !current.is_empty() {
        let word = std::mem::take(&mut current);
        *counts.entry(word.to_lowercase()).or_insert(0) += 1;
    }

    counts
}
```

This is my final solution. Let me also verify the Cargo.toml doesn't need changes - it doesn't, since I'm not adding dependencies.

Let me write out the response.