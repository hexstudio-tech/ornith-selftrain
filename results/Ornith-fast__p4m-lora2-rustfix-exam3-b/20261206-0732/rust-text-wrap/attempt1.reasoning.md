Let me analyze this task carefully.

I need to implement two functions:
1. `wrap(text: &str, width: usize) -> Vec<String>`
2. `justify(text: &str, width: usize) -> Vec<String>`

Let me understand the requirements.

### Wrap

- Paragraphs are separated by one or more blank lines (lines that are empty or contain only whitespace). In the result, paragraphs are separated by exactly one empty string; there are no empty strings at the start or at the end.
- Inside a paragraph, words are separated by any whitespace, line breaks included.
- Lines are filled greedily: a word goes on the current line if the line stays within `width` with one space before the word, otherwise it starts a new line.
- A word longer than `width` starts a new line (unless the current line is empty) and is cut into pieces of `width` characters, each on its own line; the last piece is a normal line that the next words can continue.

### Justify

The same lines as `wrap`, then every line except the last one of each paragraph is widened to exactly `width` characters by adding spaces between its words: the gaps differ by at most one space, and the wider gaps come first. A line with a single word is left as it is.

Both functions panic if `width` is 0.

Let me think about the algorithm.

First, let me parse the text into paragraphs. Paragraphs are separated by one or more blank lines. A blank line is a line that is empty or contains only whitespace.

So I need to:
1. Split the text into lines.
2. Group consecutive non-blank lines into paragraphs. Blank lines separate paragraphs.
3. For each paragraph, process the words.

Wait, but "Inside a paragraph, words are separated by any whitespace, line breaks included." So within a paragraph, I should treat all whitespace as word separators.

Let me think about how to split into paragraphs. A paragraph is a maximal sequence of non-blank lines. Blank lines (empty or whitespace-only) separate paragraphs.

Let me write a helper to split into paragraphs.

```rust
fn split_paragraphs(text: &str) -> Vec<&str> {
    let mut paragraphs = Vec::new();
    let mut current = String::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            // blank line
            if !current.trim().is_empty() {
                paragraphs.push(current.clone());
                current.clear();
            }
            // if current is empty, ignore multiple blank lines
        } else {
            current.push_str(line);
            current.push('\n');
        }
    }
    if !current.trim().is_empty() {
        paragraphs.push(current);
    }
    paragraphs
}
```

Hmm, but this might have issues. Let me think again.

Actually, let me reconsider. The text.lines() splits on line boundaries. Each line is a string. A blank line is one that is empty or contains only whitespace.

So I iterate through lines. I accumulate non-blank lines into a current paragraph. When I hit a blank line, if the current paragraph is non-empty, I finalize it.

Let me use a cleaner approach:

```rust
fn split_paragraphs(text: &str) -> Vec<Vec<&str>> {
    let mut paragraphs = Vec::new();
    let mut current: Vec<&str> = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            if !current.is_empty() {
                paragraphs.push(std::mem::take(&mut current));
            }
        } else {
            current.push(line);
        }
    }
    if !current.is_empty() {
        paragraphs.push(current);
    }
    paragraphs
}
```

This gives me paragraphs as vectors of lines.

Now for each paragraph, I need to extract words. Words are separated by any whitespace. So I can use `split_whitespace()` which splits on any whitespace and removes empty strings.

```rust
let words: Vec<&str> = paragraph.iter().flat_map(|l| l.split_whitespace()).collect();
```

Now the greedy line filling:

```rust
fn wrap_paragraph(words: Vec<&str>, width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut current: String = String::new();
    for word in words {
        if current.is_empty() {
            // start a new line
            if word.chars().count() > width {
                // cut into pieces of width
                for piece in word.chars().chunks(width) {
                    // ...
                }
            } else {
                current.push_str(word);
            }
        } else {
            // try to add word with a space before
            if current.chars().count() + 1 + word.chars().count() <= width {
                current.push(' ');
                current.push_str(word);
            } else {
                // start new line
                ...
            }
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}
```

Wait, I need to handle the case where a word is longer than width. Let me re-read.

"A word longer than `width` starts a new line (unless the current line is empty) and is cut into pieces of `width` characters, each on its own line; the last piece is a normal line that the next words can continue."

So if a word is longer than width:
- If the current line is not empty, it starts a new line first.
- Then it's cut into pieces of width characters, each on its own line.
- The last piece is a normal line that the next words can continue.

So the pieces (except possibly the last) are forced to be exactly width. The last piece is a normal line.

Let me think about this. Suppose width = 3 and word = "abcdefg" (7 chars).

Pieces: "abc", "def", "g".

"abc" is on its own line (width 3).
"def" is on its own line (width 3).
"g" is a normal line that the next words can continue.

So after processing "abcdefg", current = "g", and the next word can be added to it if it fits.

Let me reconsider the algorithm.

```rust
fn wrap_paragraph(words: Vec<&str>, width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut current: String = String::new();
    for word in words {
        let word_len = word.chars().count();
        if word_len > width {
            // word longer than width
            if !current.is_empty() {
                // start a new line
                lines.push(std::mem::take(&mut current));
            }
            // cut into pieces of width
            let chars: Vec<char> = word.chars().collect();
            let chunks = chars.chunks(width);
            let chunk_vec: Vec<&[char]> = chunks.collect();
            for (i, chunk) in chunk_vec.iter().enumerate() {
                if i + 1 < chunk_vec.len() {
                    // full piece, width chars
                    let s: String = chunk.iter().collect();
                    lines.push(s);
                } else {
                    // last piece, normal line
                    let s: String = chunk.iter().collect();
                    current = s;
                }
            }
        } else {
            if current.is_empty() {
                current.push_str(word);
            } else {
                if current.chars().count() + 1 + word_len <= width {
                    current.push(' ');
                    current.push_str(word);
                } else {
                    lines.push(std::mem::take(&mut current));
                    current.push_str(word);
                }
            }
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}
```

Wait, there's a subtlety. When the word is longer than width and the current line is empty, we cut it into pieces. The last piece becomes current. Then the next word can continue on that last piece.

But what if the last piece plus next word fits? Let me check: "the last piece is a normal line that the next words can continue." Yes, so the next word is added to the last piece if it fits.

Let me trace through an example. width = 3, words = ["abcdefg", "hi"].

Processing "abcdefg":
- word_len = 7 > 3.
- current is empty, so no new line push.
- chunks: ["abc", "def", "g"].
- i=0: "abc" pushed to lines. lines = ["abc"].
- i=1: "def" pushed to lines. lines = ["abc", "def"].
- i=2: "g" set to current. current = "g".

Processing "hi":
- word_len = 2 <= 3.
- current is not empty.
- current.chars().count() + 1 + 2 = 1 + 1 + 2 = 4 > 3.
- So push current ("g") to lines. lines = ["abc", "def", "g"].
- current = "hi".

End: current = "hi" pushed. lines = ["abc", "def", "g", "hi"].

Hmm, that seems right.

Now let me think about the greedy filling more carefully.

"Lines are filled greedily: a word goes on the current line if the line stays within `width` with one space before the word, otherwise it starts a new line."

So if current line has length L, and word has length W, then if L + 1 + W <= width, the word goes on the current line. Otherwise new line.

Wait, but what about when the current line is empty? Then there's no space before the word. So if current is empty, we just add the word (no space).

Let me reconsider. When current is empty and word fits (word_len <= width), we add it. When current is empty and word doesn't fit (word_len > width), we cut it.

Actually, my code handles the empty current case in the else branch (word_len <= width), and the word_len > width case separately. Let me double check the word_len > width case when current is empty.

If word_len > width and current is empty:
- We don't push current (it's empty).
- We cut into pieces.
- Last piece becomes current.

Good.

Now, there's a subtle issue. What if word_len > width but after cutting, the last piece... no, the last piece is always <= width.

Let me also consider: what if width is such that a word exactly equals width? word_len == width. Then word_len > width is false, so it goes to the else branch. If current is empty, we add it. If current is not empty, current.chars().count() + 1 + width > width (since current is non-empty, count >= 1, so 1 + 1 + width... wait no).

Hmm, let me reconsider. If current is not empty and word_len == width:
- current.chars().count() + 1 + word_len. current count >= 1, so >= 1 + 1 + width = width + 2 > width. So new line. Good.

OK the logic seems right.

Now let me think about the join with paragraphs.

```rust
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0, "width must be non-zero");
    let paragraphs = split_paragraphs(text);
    let mut result: Vec<String> = Vec::new();
    for (i, paragraph) in paragraphs.iter().enumerate() {
        let words: Vec<&str> = paragraph.iter().flat_map(|l| l.split_whitespace()).collect();
        let lines = wrap_paragraph(words, width);
        if i > 0 {
            result.push(String::new());
        }
        result.extend(lines);
    }
    result
}
```

Wait, "paragraphs are separated by exactly one empty string". So between paragraphs, we insert an empty string. And "there are no empty strings at the start or at the end."

So if there are N paragraphs, there are N-1 empty strings between them. My code does this: for i > 0, push empty string before the paragraph's lines.

But wait, what if a paragraph has no words? That shouldn't happen because split_paragraphs only creates paragraphs from non-blank lines, and non-blank lines have at least one non-whitespace character, so split_whitespace will produce at least one word.

Actually, let me double-check. A non-blank line has at least one non-whitespace character. So split_whitespace produces at least one word. Good.

Hmm, but wait. What if the paragraph is just whitespace? No, split_paragraphs only adds lines that are not blank (line.trim().is_empty() is false). So each line in a paragraph has non-whitespace. Good.

Now for justify.

"The same lines as `wrap`, then every line except the last one of each paragraph is widened to exactly `width` characters by adding spaces between its words: the gaps differ by at most one space, and the wider gaps come first. A line with a single word is left as it is."

So for each paragraph, all lines except the last one are justified. The last line of each paragraph is left as is.

Wait, "every line except the last one of each paragraph". So the last line of each paragraph is not justified.

Let me think about how to justify a line.

A line has words separated by single spaces (from wrap). To justify, we add spaces between words so the total length is exactly width.

Number of words = n. Number of gaps = n - 1.
Extra spaces to distribute = width - (sum of word lengths).
We distribute extra spaces among gaps. The gaps differ by at most one space, and wider gaps come first.

So if extra = E and gaps = G = n - 1:
- Each gap gets at least E / G spaces.
- The first (E % G) gaps get one extra space.

Wait, let me think. We have E extra spaces to distribute among G gaps. Each gap gets floor(E/G) or ceil(E/G). The number of gaps with ceil is E % G. And these come first.

So gap i (0-indexed) gets floor(E/G) + (1 if i < E % G else 0) extra spaces.

Then the total spaces in gap i = 1 (base) + extra.

Wait, the base is 1 space (from wrap). Then we add extra spaces.

Let me reconsider. The line currently has words separated by single spaces. Total length = sum of word lengths + (n-1) spaces. To reach width, we need to add width - total_length spaces. These are distributed among the gaps.

Let me recompute. Let word_lengths = [w_0, w_1, ..., w_{n-1}]. Sum of word lengths = S. Number of gaps = n - 1. Current total length = S + (n-1). Extra = width - (S + (n-1)) = width - S - (n-1).

Hmm wait, but actually the base gap is 1 space. So we distribute `extra` spaces among `n-1` gaps.

extra = width - S - (n - 1).

Each gap gets base 1 space + additional. Additional per gap = extra / (n-1) or extra / (n-1) + 1 for the first extra % (n-1) gaps.

Let me write:

```rust
fn justify_line(line: &str, width: usize) -> String {
    let words: Vec<&str> = line.split_whitespace().collect();
    if words.len() <= 1 {
        return line.to_string();
    }
    let n = words.len();
    let gaps = n - 1;
    let word_len_sum: usize = words.iter().map(|w| w.chars().count()).sum();
    let extra = width - word_len_sum - gaps;
    let base = extra / gaps;
    let remainder = extra % gaps;
    let mut result = String::new();
    for (i, word) in words.iter().enumerate() {
        if i > 0 {
            let mut spaces = base + 1; // base includes the 1 base space
            // wait, let me reconsider
        }
    }
}
```

Hmm, let me reconsider. The base gap is 1 space. We add `extra` spaces distributed. So gap i gets 1 + additional_i spaces where additional_i = base + (1 if i < remainder else 0), and base = extra / gaps.

So gap i total spaces = 1 + base + (1 if i < remainder else 0).

```rust
fn justify_line(line: &str, width: usize) -> String {
    let words: Vec<&str> = line.split_whitespace().collect();
    if words.len() <= 1 {
        return line.to_string();
    }
    let n = words.len();
    let gaps = n - 1;
    let word_len_sum: usize = words.iter().map(|w| w.chars().count()).sum();
    let extra = width - word_len_sum - gaps;
    let base = extra / gaps;
    let remainder = extra % gaps;
    let mut result = String::new();
    for (i, word) in words.iter().enumerate() {
        if i > 0 {
            let spaces = base + 1 + if i < remainder { 1 } else { 0 };
            for _ in 0..spaces {
                result.push(' ');
            }
        }
        result.push_str(word);
    }
    result
}
```

Wait, I need to be careful about char counting. The words are &str, and I'm counting chars. But when I push_str(word), I'm pushing the original string. Since width is counted in chars, and words are Unicode, I need to make sure the total char count is width.

Actually, let me reconsider. The word_len_sum counts chars. The extra is in chars. The spaces are ASCII spaces (1 char each). So the total char count = word_len_sum + sum of spaces = word_len_sum + gaps * (base + 1) + remainder.

Let me verify: gaps * (base + 1) + remainder = gaps * base + gaps + remainder = (extra / gaps) * gaps + gaps + (extra % gaps) = extra - (extra % gaps) + gaps + (extra % gaps) = extra + gaps.

So total = word_len_sum + extra + gaps = word_len_sum + (width - word_len_sum - gaps) + gaps = width. 

Now, the justify function:

```rust
pub fn justify(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0, "width must be non-zero");
    let paragraphs = split_paragraphs(text);
    let mut result: Vec<String> = Vec::new();
    for (i, paragraph) in paragraphs.iter().enumerate() {
        let words: Vec<&str> = paragraph.iter().flat_map(|l| l.split_whitespace()).collect();
        let lines = wrap_paragraph(words, width);
        if i > 0 {
            result.push(String::new());
        }
        let last_idx = lines.len().saturating_sub(1);
        for (j, line) in lines.iter().enumerate() {
            if j < last_idx {
                result.push(justify_line(line, width));
            } else {
                result.push(line.clone());
            }
        }
    }
    result
}
```

Wait, I'm duplicating code between wrap and justify. Let me refactor to share the paragraph splitting and wrapping logic.

Let me create a helper function that returns the raw lines (unjustified), and then wrap and justify use it.

Actually, let me reconsider the structure. Both functions need:
1. Split into paragraphs.
2. For each paragraph, wrap into lines.
3. Join paragraphs with empty strings.

For wrap, the lines are used as-is.
For justify, the lines (except last of each paragraph) are justified.

Let me create a helper:

```rust
fn wrap_lines(text: &str) -> Vec<String> {
    let paragraphs = split_paragraphs(text);
    let mut result: Vec<String> = Vec::new();
    for (i, paragraph) in paragraphs.iter().enumerate() {
        let words: Vec<&str> = paragraph.iter().flat_map(|l| l.split_whitespace()).collect();
        let lines = wrap_paragraph(words);
        if i > 0 {
            result.push(String::new());
        }
        result.extend(lines);
    }
    result
}
```

Then:
```rust
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0);
    wrap_lines(text)
}

pub fn justify(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0);
    let lines = wrap_lines(text);
    // Now justify each line except the last of each paragraph.
    // But I need to know paragraph boundaries.
}
```

Hmm, for justify, I need to know which lines are the last of each paragraph. Let me restructure.

Let me have wrap_paragraph return the lines for a paragraph, and then I process each paragraph.

```rust
fn split_paragraphs(text: &str) -> Vec<Vec<&str>> {
    let mut paragraphs = Vec::new();
    let mut current: Vec<&str> = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            if !current.is_empty() {
                paragraphs.push(std::mem::take(&mut current));
            }
        } else {
            current.push(line);
        }
    }
    if !current.is_empty() {
        paragraphs.push(current);
    }
    paragraphs
}

fn wrap_paragraph(words: Vec<&str>, width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut current: String = String::new();
    for word in words {
        let word_len = word.chars().count();
        if word_len > width {
            if !current.is_empty() {
                lines.push(std::mem::take(&mut current));
            }
            let chars: Vec<char> = word.chars().collect();
            let chunk_vec: Vec<&[char]> = chars.chunks(width).collect();
            for (i, chunk) in chunk_vec.iter().enumerate() {
                if i + 1 < chunk_vec.len() {
                    let s: String = chunk.iter().collect();
                    lines.push(s);
                } else {
                    let s: String = chunk.iter().collect();
                    current = s;
                }
            }
        } else {
            if current.is_empty() {
                current.push_str(word);
            } else {
                if current.chars().count() + 1 + word_len <= width {
                    current.push(' ');
                    current.push_str(word);
                } else {
                    lines.push(std::mem::take(&mut current));
                    current.push_str(word);
                }
            }
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}
```

Now for the main functions:

```rust
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0, "width must be non-zero");
    let paragraphs = split_paragraphs(text);
    let mut result: Vec<String> = Vec::new();
    for (i, paragraph) in paragraphs.iter().enumerate() {
        let words: Vec<&str> = paragraph.iter().flat_map(|l| l.split_whitespace()).collect();
        let lines = wrap_paragraph(words, width);
        if i > 0 {
            result.push(String::new());
        }
        result.extend(lines);
    }
    result
}

pub fn justify(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0, "width must be non-zero");
    let paragraphs = split_paragraphs(text);
    let mut result: Vec<String> = Vec::new();
    for (i, paragraph) in paragraphs.iter().enumerate() {
        let words: Vec<&str> = paragraph.iter().flat_map(|l| l.split_whitespace()).collect();
        let lines = wrap_paragraph(words, width);
        if i > 0 {
            result.push(String::new());
        }
        let last_idx = lines.len().saturating_sub(1);
        for (j, line) in lines.iter().enumerate() {
            if j < last_idx {
                result.push(justify_line(line, width));
            } else {
                result.push(line.clone());
            }
        }
    }
    result
}
```

This looks good. Let me double-check the edge cases.

Edge case: width = 0. Both functions panic. assert!(width != 0) handles this.

Edge case: empty text. split_paragraphs returns empty Vec. Both functions return empty Vec. Good.

Edge case: text with only blank lines. split_paragraphs returns empty Vec (since current is always empty). Both return empty Vec. Good.

Let me reconsider the paragraph splitting. What about text like "hello\n\n\nworld"? Lines: "hello", "", "world". 
- "hello" is not blank, current = ["hello"].
- "" is blank, current is not empty, push ["hello"], current = [].
- "world" is not blank, current = ["world"].
- End: push ["world"].
Result: [["hello"], ["world"]]. Good.

What about "hello\n   \nworld"? Lines: "hello", "   ", "world".
- "hello" not blank, current = ["hello"].
- "   " is blank (trim is empty), push ["hello"], current = [].
- "world" not blank, current = ["world"].
- End: push ["world"].
Result: [["hello"], ["world"]]. Good.

What about "hello\nworld"? Lines: "hello", "world".
- "hello" not blank, current = ["hello"].
- "world" not blank, current = ["hello", "world"].
- End: push ["hello", "world"].
Result: [["hello", "world"]]. One paragraph. Good.

Now let me reconsider the wrapping. Let me trace through an example.

Example: wrap("foo bar baz", 10).
Words: ["foo", "bar", "baz"].
- "foo": current empty, push "foo". current = "foo".
- "bar": current not empty, 3 + 1 + 3 = 7 <= 10, push " bar". current = "foo bar".
- "baz": current not empty, 7 + 1 + 3 = 11 > 10, push "foo bar" to lines, current = "baz".
- End: push "baz".
Lines: ["foo bar", "baz"]. Good.

Example: wrap("foo bar baz", 7).
- "foo": current = "foo".
- "bar": 3 + 1 + 3 = 7 <= 7, push " bar". current = "foo bar".
- "baz": 7 + 1 + 3 = 11 > 7, push "foo bar", current = "baz".
Lines: ["foo bar", "baz"]. Good.

Example: wrap("abc def", 3).
- "abc": current = "abc".
- "def": 3 + 1 + 3 = 7 > 3, push "abc", current = "def".
Lines: ["abc", "def"]. Good.

Now the long word case. Example: wrap("abcdefgh", 3).
- "abcdefgh": word_len = 8 > 3. current empty, no push. chunks: ["abc", "def", "gh"]. 
  - i=0: "abc" pushed. lines = ["abc"].
  - i=1: "def" pushed. lines = ["abc", "def"].
  - i=2: "gh" set to current. current = "gh".
- End: push "gh". lines = ["abc", "def", "gh"].
Good.

Example: wrap("ab cdefgh", 3).
- "ab": current empty, current = "ab".
- "cdefgh": word_len = 6 > 3. current not empty, push "ab". lines = ["ab"]. chunks: ["cde", "fgh"].
  - i=0: "cde" pushed. lines = ["ab", "cde"].
  - i=1: "fgh" set to current. current = "fgh".
- End: push "fgh". lines = ["ab", "cde", "fgh"].
Good.

Example: wrap("ab cdefgh i", 3).
- "ab": current = "ab".
- "cdefgh": word_len = 6 > 3. push "ab". lines = ["ab"]. chunks: ["cde", "fgh"].
  - i=0: "cde" pushed. lines = ["ab", "cde"].
  - i=1: "fgh" set to current. current = "fgh".
- "i": word_len = 1 <= 3. current not empty, 3 + 1 + 1 = 5 > 3, push "fgh". lines = ["ab", "cde", "fgh"]. current = "i".
- End: push "i". lines = ["ab", "cde", "fgh", "i"].
Good. The last piece "fgh" couldn't continue with "i" because it didn't fit.

Example where last piece continues: wrap("abcde f", 3).
- "abcde": word_len = 5 > 3. current empty. chunks: ["abc", "de"].
  - i=0: "abc" pushed. lines = ["abc"].
  - i=1: "de" set to current. current = "de".
- "f": word_len = 1 <= 3. current not empty, 2 + 1 + 1 = 4 > 3, push "de". lines = ["abc", "de"]. current = "f".
- End: push "f". lines = ["abc", "de", "f"].

Hmm, "de" + "f" = "def" which is 3 chars, fits! But 2 + 1 + 1 = 4 > 3. So it doesn't fit with a space. Right, because we need a space between words. "de f" is 4 chars. So new line. Correct.

Let me try: wrap("abcde fg", 4).
- "abcde": word_len = 5 > 4. current empty. chunks: ["abc", "de"].
  - i=0: "abc" pushed. lines = ["abc"].
  - i=1: "de" set to current. current = "de".
- "fg": word_len = 2 <= 4. current not empty, 2 + 1 + 2 = 5 > 4, push "de". lines = ["abc", "de"]. current = "fg".
- End: push "fg". lines = ["abc", "de", "fg"].
"de fg" = 5 chars > 4. Correct.

Let me try: wrap("abcde f", 4).
- "abcde": chunks ["abc", "de"]. current = "de".
- "f": 2 + 1 + 1 = 4 <= 4, push " f". current = "de f".
- End: push "de f". lines = ["abc", "de f"].
"de f" = 4 chars. Correct. The last piece "de" continued with "f".

Good.

Now let me reconsider justify.

Example: justify("foo bar baz", 10).
Lines from wrap: ["foo bar", "baz"].
- "foo bar": not last line. words = ["foo", "bar"]. n = 2, gaps = 1. word_len_sum = 6. extra = 10 - 6 - 1 = 3. base = 3, remainder = 0. gap 0 gets 1 + 3 = 4 spaces. Result: "foo    baz" (foo + 4 spaces + baz = 3 + 4 + 3 = 10). Good.
- "baz": last line. Left as is.
Result: ["foo    baz", "baz"]. Good.

Example: justify("foo bar baz qux", 15).
Wrap: words = ["foo", "bar", "baz", "qux"].
- "foo": current = "foo".
- "bar": 3+1+3 = 7 <= 15, current = "foo bar".
- "baz": 7+1+3 = 11 <= 15, current = "foo bar baz".
- "qux": 11+1+3 = 15 <= 15, current = "foo bar baz qux".
- End: push "foo bar baz qux".
Lines: ["foo bar baz qux"]. Only one line, so it's the last line, left as is.
Result: ["foo bar baz qux"]. Good.

Example: justify("foo bar baz qux", 14).
- "foo": current = "foo".
- "bar": 7 <= 14, current = "foo bar".
- "baz": 11 <= 14, current = "foo bar baz".
- "qux": 11+1+3 = 15 > 14, push "foo bar baz", current = "qux".
- End: push "qux".
Lines: ["foo bar baz", "qux"].
- "foo bar baz": not last. words = ["foo", "bar", "baz"]. n = 3, gaps = 2. word_len_sum = 9. extra = 14 - 9 - 2 = 3. base = 1, remainder = 1. gap 0 gets 1 + 1 + 1 = 3 spaces (i=0 < remainder=1). gap 1 gets 1 + 1 = 2 spaces. Result: "foo   bar  baz" = 3 + 3 + 3 + 2 + 3 = 14. Good. Wider gaps first.
- "qux": last line. Left as is.
Result: ["foo   bar  baz", "qux"]. Good.

Let me double check the gap calculation. extra = 3, gaps = 2. base = 3/2 = 1, remainder = 3%2 = 1.
- gap 0: 1 (base space) + 1 (base) + 1 (remainder, since 0 < 1) = 3 spaces.
- gap 1: 1 (base space) + 1 (base) + 0 = 2 spaces.
Total spaces = 3 + 2 = 5. Word lengths = 9. Total = 14. Good.

Now, let me reconsider the "single word" case for justify.

Example: justify("hello", 10).
Lines: ["hello"]. Last line, left as is. Result: ["hello"].

Example: justify("hello world", 20).
Wrap: 
- "hello": current = "hello".
- "world": 5+1+5 = 11 <= 20, current = "hello world".
Lines: ["hello world"]. Last line. Left as is. Result: ["hello world"].

Example: justify("hello world foo", 20).
Wrap:
- "hello": current = "hello".
- "world": 11 <= 20, current = "hello world".
- "foo": 11+1+3 = 15 <= 20, current = "hello world foo".
Lines: ["hello world foo"]. Last line. Result: ["hello world foo"].

Hmm, what about a single word on a non-last line? That can happen with long words.

Example: justify("abcdefgh ij", 3).
Wrap:
- "abcdefgh": word_len = 8 > 3. chunks ["abc", "def", "gh"]. current = "gh".
- "ij": word_len = 2 <= 3. current not empty, 2+1+2 = 5 > 3, push "gh". current = "ij".
- End: push "ij".
Lines: ["abc", "def", "gh", "ij"].
- "abc": not last. Single word. Left as is. "abc".
- "def": not last. Single word. Left as is. "def".
- "gh": not last. Single word. Left as is. "gh".
- "ij": last. Left as is. "ij".
Result: ["abc", "def", "gh", "ij"].

Hmm, but wait. The justify spec says "A line with a single word is left as it is." So even non-last lines with single words are left as is. My code handles this in justify_line (returns line if words.len() <= 1). Good.

But wait, there's a subtlety. What if a single-word line can't reach width? Like "abc" with width 3. It's already width 3. But what about "abc" with width 5? Then it can't be justified to 5 chars by adding spaces (no gaps). So it's left as is. The spec says single word lines are left as is. Good.

Now, let me reconsider whether the justify should pad single-word lines. The spec is clear: "A line with a single word is left as it is." So no padding.

Let me reconsider the whole thing once more.

Actually, wait. I want to reconsider the case where a word is longer than width and it's the only content. Let me re-read:

"A word longer than `width` starts a new line (unless the current line is empty) and is cut into pieces of `width` characters, each on its own line; the last piece is a normal line that the next words can continue."

So the pieces of width are forced (each on its own line). The last piece is normal. My code does this. Good.

Now, one concern: when I cut a word into pieces, the pieces of width are pushed directly to lines, not through the greedy logic. That's correct because they're forced.

Let me reconsider: what if width is 1? Then every word is cut into single chars. Let me trace wrap("ab", 1).
- "ab": word_len = 2 > 1. current empty. chunks: ["a", "b"].
  - i=0: "a" pushed. lines = ["a"].
  - i=1: "b" set to current. current = "b".
- End: push "b". lines = ["a", "b"].
Good.

justify("ab", 1):
Lines: ["a", "b"]. Both single words. Left as is. Result: ["a", "b"]. Good.

Now let me reconsider the panic condition. "Both functions panic if `width` is 0." My assert handles this. But let me make sure the assert message is reasonable. Actually, the exact message doesn't matter for panic, but let me keep it clear.

Hmm, wait. Actually, I realize there might be an issue with how I handle the chunks. Let me reconsider.

`chars.chunks(width)` — this is `slice::chunks` on a `&[char]`. It returns an iterator of `&[char]`. Each chunk has at most `width` elements. Good.

But wait, I

Time is up. Stop thinking and write the final answer now.