Let me analyze this task carefully.

I need to implement two functions:
1. `wrap(text, width) -> Vec<String>`
2. `justify(text, width) -> Vec<String>`

Lengths are counted in characters (`char`), not bytes. Both functions panic if `width` is 0.

## Wrap rules:
- Paragraphs are separated by one or more blank lines (lines that are empty or contain only whitespace). In the result, paragraphs are separated by exactly one empty string; there are no empty strings at the start or at the end.
- Inside a paragraph, words are separated by any whitespace, line breaks included.
- Lines are filled greedily: a word goes on the current line if the line stays within `width` with one space before the word, otherwise it starts a new line.
- A word longer than `width` starts a new line (unless the current line is empty) and is cut into pieces of `width` characters, each on its own line; the last piece is a normal line that the next words can continue.

## Justify rules:
- The same lines as `wrap`, then every line except the last one of each paragraph is widened to exactly `width` characters by adding spaces between its words: the gaps differ by at most one space, and the wider gaps come first. A line with a single word is left as it is.

Let me think about the algorithm.

First, let me split text into paragraphs. A paragraph is a maximal sequence of non-blank lines. Blank lines separate paragraphs.

Wait, let me re-read: "Paragraphs are separated by one or more blank lines (lines that are empty or contain only whitespace)."

So I need to split the text into lines, then group non-blank lines into paragraphs, separated by blank lines.

Actually, let me think. The text is a sequence of lines. Lines that are empty or contain only whitespace are "blank lines". Paragraphs are separated by one or more blank lines.

So the algorithm:
1. Split text into lines.
2. Group consecutive non-blank lines into paragraphs. Blank lines separate paragraphs.
3. For each paragraph, apply the wrapping algorithm.
4. Join paragraphs with empty strings.

Let me think about how to split lines. In Rust, `str::lines()` splits on `\n` and strips a trailing `\r`. That should be fine for most cases. But let me consider edge cases. Actually, `lines()` handles `\r\n` and `\n`. Let me use `lines()`.

Wait, but I need to be careful. Let me think about what "line" means. Let's use `text.lines()`.

For each line, check if it's blank: `line.trim().is_empty()`.

Now, let me group into paragraphs. I'll iterate over lines, and build up paragraphs.

```rust
let paragraphs: Vec<Vec<&str>> = ...;
```

Actually let me think of a cleaner approach.

```rust
fn get_paragraphs(text: &str) -> Vec<Vec<&str>> {
    let mut paragraphs = Vec::new();
    let mut current = Vec::new();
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

Now for each paragraph, I need to wrap the words.

Inside a paragraph, words are separated by any whitespace. So I should collect all words from all lines in the paragraph, splitting on whitespace.

```rust
let words: Vec<&str> = paragraph.iter().flat_map(|line| line.split_whitespace()).collect();
```

`split_whitespace` splits on any Unicode whitespace and removes empty strings. Good.

Now the wrapping algorithm. Let me think.

I'll build lines greedily. Let me maintain a current line (as a `Vec<&str>` or a `String`).

Let me think about the greedy filling:
- A word goes on the current line if the line stays within `width` with one space before the word, otherwise it starts a new line.

So if current line is empty, just add the word (no space). If current line is non-empty, adding the word requires one space before it, so total length = current length + 1 + word length. If that's <= width, add it. Otherwise, start a new line.

Now the special case: "A word longer than `width` starts a new line (unless the current line is empty) and is cut into pieces of `width` characters, each on its own line; the last piece is a normal line that the next words can continue."

So if a word is longer than width:
- If the current line is empty, just start cutting the word into pieces of width.
- If the current line is non-empty, start a new line first, then cut the word into pieces of width.

Wait, let me re-read: "A word longer than `width` starts a new line (unless the current line is empty)". So if the current line is non-empty, the word starts a new line. Then it's cut into pieces of `width` characters, each on its own line. The last piece is a normal line that the next words can continue.

Hmm, so when we cut a long word into pieces, each piece goes on its own line. The last piece is a "normal line" meaning subsequent words can be added to it (following the greedy rule).

Let me think about the pieces. A word of length L (in chars) is cut into pieces of width chars: piece1 = chars[0..width], piece2 = chars[width..2*width], etc. The last piece is the remainder.

Each piece is on its own line. So if word length is 10 and width is 3, pieces are: chars[0..3], chars[3..6], chars[6..9], chars[9..10]. That's 4 lines.

The last piece (chars[9..10]) is a normal line. So the next word can be added to it if it fits.

Let me code this.

```rust
fn wrap_paragraph(words: Vec<&str>, width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut current: Option<String> = None; // None means empty line
    
    for word in words {
        let word_len = word.chars().count();
        
        if word_len > width {
            // Cut into pieces
            // First, if current line is non-empty, start a new line
            if current.is_some() {
                lines.push(current.take().unwrap());
                current = None;
            }
            
            // Now cut the word into pieces of width
            let chars: Vec<char> = word.chars().collect();
            let mut idx = 0;
            while idx < chars.len() {
                let piece_len = width.min(chars.len() - idx);
                let piece: String = chars[idx..idx+piece_len].iter().collect();
                if idx + piece_len < chars.len() {
                    // Not the last piece, push as its own line
                    lines.push(piece);
                } else {
                    // Last piece, set as current line
                    current = Some(piece);
                }
                idx += width;
            }
        } else {
            // Normal word
            match &current {
                None => {
                    current = Some(word.to_string());
                }
                Some(cur) => {
                    let new_len = cur.chars().count() + 1 + word_len;
                    if new_len <= width {
                        current.as_mut().unwrap().push(' ');
                        current.as_mut().unwrap().push_str(word);
                    } else {
                        lines.push(current.take().unwrap());
                        current = Some(word.to_string());
                    }
                }
            }
        }
    }
    
    if let Some(cur) = current {
        lines.push(cur);
    }
    
    lines
}
```

Wait, there's an issue with the long word case. When the current line is non-empty and we start a new line, then we cut the word. But what if the last piece could fit with... no, the last piece is always on its own line and the next word continues from there. Let me re-read.

"A word longer than `width` starts a new line (unless the current line is empty) and is cut into pieces of `width` characters, each on its own line; the last piece is a normal line that the next words can continue."

So yes, the last piece becomes the current line, and the next word follows the greedy rule.

Hmm wait, but there's a subtle issue. When the current line is non-empty and we have a long word, we start a new line. But actually, should we first check if the word fits on the current line? No, because the word is longer than width, so it can never fit on a line with other words (since even the word alone exceeds width, adding a space and word would exceed width). Actually wait, the word alone is longer than width, so it definitely doesn't fit on a non-empty current line. So starting a new line is correct.

But actually, let me reconsider. The greedy rule says "a word goes on the current line if the line stays within width with one space before the word". A word longer than width can never satisfy this on a non-empty line. So it always starts a new line. And on the new line, it's cut into pieces.

OK my logic seems right. But let me double check the "unless the current line is empty" part. If current line is empty (None), we don't start a new line; we just start cutting from the current (empty) line. So the first piece goes on the current line.

Let me trace through: current is None, word is long. We skip the "start new line" part. Then we cut: first piece becomes current (Some). Subsequent pieces are pushed as lines. Last piece becomes current. Good.

Now, when current is Some (non-empty) and word is long: we push current as a line, set current to None. Then cut: first piece becomes current, etc. Good.

Let me reconsider the greedy case more carefully. Actually, I realize there might be an issue with how I handle the pieces. Let me re-examine.

Actually, wait. Let me reconsider the case where the word is exactly `width` long. `word_len > width` is false, so it's treated as a normal word. Good. A word of exactly width fits on its own line.

Let me reconsider: what if `word_len == width` and current is empty? Then current = Some(word). Good. What if current is non-empty? new_len = cur_len + 1 + width > width, so it starts a new line. Good.

Now let me think about the greedy rule once more. "a word goes on the current line if the line stays within width with one space before the word". So the condition is `cur_len + 1 + word_len <= width`. If true, add with a space. Otherwise new line. Yes.

Now let me think about `justify`.

"The same lines as `wrap`, then every line except the last one of each paragraph is widened to exactly `width` characters by adding spaces between its words: the gaps differ by at most one space, and the wider gaps come first. A line with a single word is left as it is."

So for each line (except the last line of each paragraph), if it has more than one word, we add spaces to make it exactly width characters.

Wait, "except the last one of each paragraph". So the last line of each paragraph is NOT justified. Only lines that are not the last line of their paragraph are justified.

Hmm, but wait. Let me re-read. "every line except the last one of each paragraph". So within a paragraph, all lines except the last are justified. The last line of each paragraph is left as-is.

Let me think about the justification algorithm. Given a line with words w1, w2, ..., wn (n >= 2), and we want to make it exactly width characters.

Total characters in words: sum of word lengths. Let's call it `word_chars`. Number of gaps: n - 1. Total spaces to add: `width - word_chars`.

We distribute these spaces among the gaps. The gaps differ by at most one space, and wider gaps come first.

So each gap gets at least `base = spaces / (n-1)` spaces, and the first `spaces % (n-1)` gaps get one extra space.

Wait, let me think. We have `spaces` total spaces to distribute among `n-1` gaps. `base = spaces / (n-1)`, `remainder = spaces % (n-1)`. The first `remainder` gaps get `base + 1` spaces, the rest get `base`.

Let me verify: total = remainder * (base + 1) + (n-1-remainder) * base = remainder*base + remainder + (n-1)*base - remainder*base = remainder + (n-1)*base = remainder + spaces - remainder = spaces. 

Let me code this.

```rust
fn justify_line(words: Vec<&str>, width: usize) -> String {
    if words.len() <= 1 {
        return words.join(" ");
    }
    
    let word_chars: usize = words.iter().map(|w| w.chars().count()).sum();
    let gaps = words.len() - 1;
    let spaces = width - word_chars;
    let base = spaces / gaps;
    let remainder = spaces % gaps;
    
    let mut result = String::new();
    for (i, word) in words.iter().enumerate() {
        if i > 0 {
            // Add spaces
            let num_spaces = base + if i - 1 < remainder { 1 } else { 0 };
            for _ in 0..num_spaces {
                result.push(' ');
            }
        }
        result.push_str(word);
    }
    
    result
}
```

Wait, I need to make sure the result is exactly width. Let me double check. word_chars + spaces = word_chars + (width - word_chars) = width. And I'm adding exactly `spaces` spaces total. And the words take `word_chars`. So total is width. Good.

But wait, there's a subtle issue. What if the line doesn't need justification because it's already the right length or can't be widened? Actually, the greedy wrapping guarantees that each line (except long-word pieces) is filled as much as possible, so word_chars + at least one space per gap should be <= width. Let me think... Actually, the greedy algorithm ensures that adding one more word would exceed width. So the current line has the maximum number of words that fit. This means word_chars + (gaps) spaces <= width (since adding another word with a space would exceed). Actually, word_chars + gaps <= width. So spaces = width - word_chars >= gaps >= 1 (for n >= 2). So base >= 1. Good, there's always room.

Hmm wait, but what about long word pieces? Those are single pieces on their own lines. When justified, a piece is a "word" in the line. If a line has a single piece (single word), it's left as-is. But could a long-word last piece have subsequent words added? Yes. So the last piece line could have multiple words.

Wait, but actually there's a subtlety. Let me reconsider. When we have a long word cut into pieces, the pieces are pushed as lines. But then the last piece becomes the current line, and subsequent words can be added. So a line could be like "piece1 word2 word3". When justified, we treat each space-separated token as a word.

Hmm, but actually the pieces themselves don't contain spaces (they're substrings of a word). And the words don't contain spaces. So each line, when split by whitespace, gives the tokens. Good.

Wait, but there's a subtlety with justification and the pieces. Let me re-read the justify spec: "The same lines as `wrap`, then every line except the last one of each paragraph is widened to exactly `width` characters by adding spaces between its words".

So "its words" - the words in the line. For a line with long-word pieces, the pieces are the words. So we justify between them. That seems right.

Let me reconsider the overall structure.

```rust
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0, "width must be non-zero");
    
    let paragraphs = get_paragraphs(text);
    let mut result: Vec<String> = Vec::new();
    
    for (i, paragraph) in paragraphs.iter().enumerate() {
        if i > 0 {
            result.push(String::new());
        }
        let words: Vec<&str> = paragraph.iter().flat_map(|line| line.split_whitespace()).collect();
        let lines = wrap_paragraph(words, width);
        result.extend(lines);
    }
    
    result
}
```

And justify:

```rust
pub fn justify(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0, "width must be non-zero");
    
    let paragraphs = get_paragraphs(text);
    let mut result: Vec<String> = Vec::new();
    
    for (i, paragraph) in paragraphs.iter().enumerate() {
        if i > 0 {
            result.push(String::new());
        }
        let words: Vec<&str> = paragraph.iter().flat_map(|line| line.split_whitespace()).collect();
        let lines = wrap_paragraph(words, width);
        
        // Justify all lines except the last
        let n = lines.len();
        for (j, line) in lines.iter().enumerate() {
            if j < n - 1 {
                // Justify
                let line_words: Vec<&str> = line.split_whitespace().collect();
                result.push(justify_line(line_words, width));
            } else {
                result.push(line.clone());
            }
        }
    }
    
    result
}
```

Hmm wait, but I'm computing wrap_paragraph twice. Let me refactor to share the code. Actually, let me just have a helper that does the wrapping, and both wrap and justify use it.

Let me reconsider the panic condition. "Both functions panic if `width` is 0." I'll use `assert!(width != 0)`. Or maybe I should use a more explicit panic. Let me use `assert!(width != 0, "width cannot be zero")`.

Actually, let me reconsider whether I should panic or just handle it. The task says "Both functions panic if width is 0." So I'll add an assert.

Now let me reconsider the long-word cutting more carefully with an example.

Example: word = "abcdefghijklmnop" (16 chars), width = 3.
Pieces: "abc", "def", "ghi", "jkl", "mno", "p".
So 5 lines of 3 chars and 1 line of 1 char.

Let me trace my code:
- chars = [a,b,c,...,p], len 16.
- idx = 0: piece_len = min(3, 16) = 3, piece = "abc". idx + piece_len = 3 < 16, so push "abc". idx = 3.
- idx = 3: piece_len = 3, piece = "def". 6 < 16, push. idx = 6.
- idx = 6: "ghi", push. idx = 9.
- idx = 9: "jkl", push. idx = 12.
- idx = 12: piece_len = min(3, 4) = 3, "mno". 15 < 16, push. idx = 15.
- idx = 15: piece_len = min(3, 1) = 1, "p". 16 < 16 is false, so set current = Some("p"). idx = 18.
- Loop ends. current = Some("p") pushed at end.

So lines: "abc", "def", "ghi", "jkl", "mno", "p". Correct.

Now, another consideration: what if the word length is a multiple of width? E.g., word = "abcdef" (6 chars), width = 3.
- idx = 0: "abc", 3 < 6, push. idx = 3.
- idx = 3: piece_len = 3, "def". 6 < 6 is false, so current = Some("def"). idx = 6.
- Loop ends. current = "def" pushed.
Lines: "abc", "def". Correct.

Now, what about the case where the current line is non-empty and we have a long word? Let me trace.

Example: current line = "hi" (2 chars), width = 3. Next word = "abcdef" (6 chars).
- word_len = 6 > 3.
- current is Some("hi"), so push "hi", current = None.
- Cut "abcdef": "abc" pushed, "def" becomes current.
- Lines so far: "hi", "abc". current = "def".
Next word = "xy" (2 chars).
- word_len = 2 <= 3.
- current = Some("def"), new_len = 3 + 1 + 2 = 6 > 3. So push "def", current = Some("xy").
- Lines: "hi", "abc", "def". current = "xy".
End. push "xy".
Final lines: "hi", "abc", "def", "xy".

Hmm, that seems reasonable.

Now let me reconsider the greedy rule for the long word pieces. When the current line is empty and we have a long word, the pieces start on the current line. Good.

But wait, there's a subtle issue. What if a word is longer than width, and the current line is empty, but the word's first piece... well, the first piece is exactly width chars, so it fills the line. Then subsequent pieces are on new lines. That's correct per the spec: "is cut into pieces of width characters, each on its own line".

Hmm, wait. Let me re-read: "A word longer than `width` starts a new line (unless the current line is empty) and is cut into pieces of `width` characters, each on its own line".

So each piece is on its own line. My code does that. Good.

Now, let me reconsider: "the last piece is a normal line that the next words can continue." So the last piece is a normal line. The next word follows the greedy rule: if it fits (current_len + 1 + word_len <= width), add it; otherwise new line. My code handles this because after cutting, current = Some(last_piece), and the next word goes through the normal branch.

OK, I think the logic is correct. Let me also handle the edge case where width is larger than any word. Then everything is one line per paragraph (well, unless words don't fit... but if width is huge, all words fit on one line). Let me trace.

Example: "hello world foo", width = 100.
- words = ["hello", "world", "foo"].
- "hello": current = None -> current = "hello".
- "world": current = "hello", new_len = 5 + 1 + 5 = 11 <= 100. current = "hello world".
- "foo": new_len = 11 + 1 + 3 = 15 <= 100. current = "hello world foo".
- End. push "hello world foo".
Lines: ["hello world foo"]. Correct.

Now let me reconsider the panic. Actually, I want to make sure the assert message is reasonable. Let me use `assert!(width != 0, "width must be greater than 0")`.

Hmm, actually, let me reconsider whether the tests might check for a specific panic message. Probably not, just that it panics. Let me use a simple assert.

Now, let me reconsider the line splitting. I'm using `text.lines()`. This splits on `\n` and strips `\r`. But what about other line separators? In Rust, `str::lines()` splits on `\n` and also handles `\r\n`. It does NOT split on other Unicode line separators like `\v`, `\f`, `\x1c`, etc. But for this task, I think `\n` and `\r\n` are sufficient.

Wait, but `split_whitespace` also treats `\r` as whitespace, so even if a line has a trailing `\r`, it would be handled. But since I'm using `lines()` which strips `\r`, it's fine.

Actually, let me reconsider. If I use `lines()`, then a line "hello\r" becomes "hello". Good. And blank lines (empty or whitespace) are detected via `trim().is_empty()`.

Let me reconsider: what counts as a blank line? "lines that are empty or contain only whitespace". So `line.trim().is_empty()`. But wait, `trim()` removes leading/trailing whitespace including `\r`, `\n`, spaces, tabs, etc. So a line with only spaces/tabs is blank. Good.

Hmm, but there's a subtlety. What if a line is "  \n"? After `lines()`, it becomes "  " (well, actually the line content). `trim()` makes it empty. So it's blank. Good.

Let me now also reconsider: the problem says "Inside a paragraph, words are separated by any whitespace, line breaks included." So within a paragraph, words from different lines are treated as a continuous stream. My code flattens all lines and splits on whitespace. Good.

Let me now write the complete code.

```rust
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0, "width must be greater than 0");

    let paragraphs = get_paragraphs(text);
    let mut result: Vec<String> = Vec::new();

    for (i, paragraph) in paragraphs.iter().enumerate() {
        if i > 0 {
            result.push(String::new());
        }
        let words: Vec<&str> = paragraph.iter().flat_map(|line| line.split_whitespace()).collect();
        result.extend(wrap_paragraph(&words, width));
    }

    result
}

pub fn justify(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0, "width must be greater than 0");

    let paragraphs = get_paragraphs(text);
    let mut result: Vec<String> = Vec::new();

    for (i, paragraph) in paragraphs.iter().enumerate() {
        if i > 0 {
            result.push(String::new());
        }
        let words: Vec<&str> = paragraph.iter().flat_map(|line| line.split_whitespace()).collect();
        let lines = wrap_paragraph(&words, width);

        let n = lines.len();
        for (j, line) in lines.iter().enumerate() {
            if j < n - 1 {
                let line_words: Vec<&str> = line.split_whitespace().collect();
                result.push(justify_line(&line_words, width));
            } else {
                result.push(line.clone());
            }
        }
    }

    result
}

fn get_paragraphs(text: &str) -> Vec<Vec<&str>> {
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

fn wrap_paragraph(words: &[&str], width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut current: Option<String> = None;

    for &word in words {
        let word_len = word.chars().count();

        if word_len > width {
            if current.is_some() {
                lines.push(current.take().unwrap());
                current = None;
            }

            let chars: Vec<char> = word.chars().collect();
            let mut idx = 0;
            while idx < chars.len() {
                let piece_len = width.min(chars.len() - idx);
                let piece: String = chars[idx..idx + piece_len].iter().collect();
                if idx + piece_len < chars.len() {
                    lines.push(piece);
                } else {
                    current = Some(piece);
                }
                idx += width;
            }
        } else {
            match &current {
                None => {
                    current = Some(word.to_string());
                }
                Some(cur) => {
                    let new_len = cur.chars().count() + 1 + word_len;
                    if new_len <= width {
                        cur.push(' ');
                        cur.push_str(word);
                    } else {
                        lines.push(current.take().unwrap());
                        current = Some(word.to_string());
                    }
                }
            }
        }
    }

    if let Some(cur) = current {
        lines.push(cur);
    }

    lines
}

fn justify_line(words: &[&str], width: usize) -> String {
    if words.len() <= 1 {
        return words.join(" ");
    }

    let word_chars: usize = words.iter().map(|w| w.chars().count()).sum();
    let gaps = words.len() - 1;
    let spaces = width - word_chars;
    let base = spaces / gaps;
    let remainder = spaces % gaps;

    let mut result = String::with_capacity(width);
    for (i, word) in words.iter().enumerate() {
        if i > 0 {
            let num_spaces = base + if i <= remainder { 1 } else { 0 };
            for _ in 0..num_spaces {
                result.push(' ');
            }
        }
        result.push_str(word);
    }

    result
}
```

Wait, I have a bug in justify_line. The remainder gaps (the first `remainder` gaps) get extra space. The gaps are between words. Gap i is between word[i-1] and word[i], for i from 1 to n-1. So gap index i (1-based) gets extra if i <= remainder. Let me re-check.

Gaps: between word[0] and word[1] is gap 1 (using 1-based gap numbering). Between word[i-1] and word[i] is gap i. So when I'm about to add word[i] (i from 1 to n-1), I add gap i. This gap gets extra space if i <= remainder.

In my code, `if i <= remainder` where i is the word index (0-based). When adding word[i] (i from 1), the gap is gap i (1-based, since it's the i-th gap). So `i <= remainder` is correct.

Let me verify with an example. words = ["cat", "is", "on", "mat"], width = 12.
word_chars = 3 + 2 + 2 + 3 = 10. gaps = 3. spaces = 12 - 10 = 2. base = 0, remainder = 2.
- i=0: "cat".
- i=1: gap 1, 1 <= 2, so 0+1 = 1 space. "cat is".
- i=2: gap 2, 2 <= 2, so 0+1 = 1 space. "cat is on".
- i=3: gap 3, 3 <= 2 false, so 0 spaces. "cat is on mat".
Result: "cat is on mat" (13 chars?). Wait, let me count: "cat" (3) + " " (1) + "is" (2) + " " (1) + "on" (2) + " " (0) + "mat" (3) = 3+1+2+1+2+0+3 = 12. Correct!

But wait, the gaps differ by at most one space. Here gaps are 1, 1, 0. Differ by 1. Wider gaps first (the first two gaps have 1 space). Correct.

Another example: words = ["ab", "cd", "ef", "gh", "ij"], width = 15.
word_chars = 2*5 = 10. gaps = 4. spaces = 5. base = 1, remainder = 1.
- i=0: "ab".
- i=1: gap 1, 1 <= 1, 1+1 = 2 spaces. "ab  cd".
- i=2: gap 2, 2 <= 1 false, 1 space. "ab  cd ef".
- i=3: gap 3, 1 space. "ab  cd ef gh".
- i=4: gap 4, 1 space. "ab  cd ef gh ij".
Count: 2 + 2 + 2 + 1 + 2 + 1 + 2 + 1 + 2 = 15. Correct!

Gaps: 2, 1, 1, 1. Differ by 1. Wider first. Correct.

Great.

Now let me reconsider the edge case for justify where a line has a single word. "A line with a single word is left as it is." My code returns `words.join(" ")` which for a single word is just the word. Good.

But wait, could a justified line have a single word but still need to reach width? The spec says "A line with a single word is left as it is." So even if it's shorter than width, we don't pad it. Hmm, but that would mean the line isn't `width` characters. Let me re-read.

"every line except the last one of each paragraph is widened to exactly `width` characters by adding spaces between its words: ... A line with a single word is left as it is."

So a single-word line is left as-is, not padded. This makes sense because you can't add spaces between a single word. So the line might be shorter than width. OK.

But wait, when would a single-word line (not the last line of paragraph) occur? If a word is longer than width, its pieces are single words on their own lines. Those get justified but since they're single words, left as-is. Also, a word exactly equal to width on its own line. Or a word that doesn't fit with previous words.

Actually, let me reconsider. Consider the greedy wrap. A word that's longer than width gets cut. The pieces are single words. If the piece is the last piece and the next word fits, it becomes multi-word. Otherwise it stays single.

Also, a regular word that starts a new line (because it doesn't fit with the previous) but then no other word fits after it. That would be a single-word line.

Hmm, but actually, wait. Let me reconsider whether single-word non-last lines should be padded. The spec explicitly says "A line with a single word is left as it is." So no padding. Good.

Now, let me reconsider the case where the greedy wrap produces a line and then justify. Actually, I realize there might be a subtle issue with the last line of a paragraph. Let me re-read.

"every line except the last one of each paragraph is widened to exactly `width` characters".

So the last line of each paragraph is NOT justified (left as wrap produced it). My code does `if j < n - 1 { justify } else { keep }`. Good.

Let me now think about potential issues with the `lines()` method and trailing newline. If text ends with `\n`, `lines()` doesn't produce a trailing empty string. E.g., "a\n".lines() yields ["a"]. Good. "a\n\n".lines() yields ["a"]. Good (the second \n creates an empty line which is blank, but since current already has "a" pushed... wait let me trace).

"a\n\n".lines() = ["a", ""].
- line "a": not blank, current = ["a"].
- line "": blank, current not empty, push ["a"], current = [].
End. current empty, don't push.
Paragraphs: [["a"]]. Good.

What about "\n\na\n\nb\n\n"?
lines() = ["", "", "a", "", "b", ""].
- "": blank, current empty, skip.
- "": blank, current empty, skip.
- "a": current = ["a"].
- "": blank, push ["a"], current = [].
- "b": current = ["b"].
- "": blank, push ["b"], current = [].
Paragraphs: [["a"], ["b"]]. Good.

Now let me reconsider a potential issue: what if there are leading blank lines? They're ignored because current is empty. Good, no empty strings at start.

What about the join between paragraphs? I push "" between paragraphs. So result = [para1_lines..., "", para2_lines..., "", para3_lines...]. No empty at start or end (assuming paragraphs are non-empty). Good.

Wait, but what if a paragraph's wrap produces lines, and then I push "", then next paragraph. The "" is exactly one empty string between paragraphs. Good.

Let me reconsider: "there are no empty strings at the start or at the end." Since I only push "" between paragraphs (i > 0), and the first paragraph doesn't get a leading "", and the last paragraph doesn't get a trailing "". Good.

Now, let me reconsider the case of empty text. `"".lines()` yields nothing (empty iterator). So paragraphs = []. result = []. Good.

What about text with only blank lines? Same, paragraphs = [], result = []. Good.

Let me now reconsider the char counting. I use `word.chars().count()` for lengths. And for pieces, I collect into `Vec<char>` and slice. Good, this handles multi-byte UTF-8 correctly.

Wait, in justify_line, I use `w.chars().count()` for word_chars. And I push_str(word) which pushes the original string. So the length in chars is correct. Good.

Let me reconsider: in justify_line, `result` capacity is `width`. But width is in chars. `String::with_capacity` takes bytes. Since I push ASCII spaces and the words, the bytes might be more than width if words are multi-byte. But capacity is just a hint, so it's fine. Actually, let me not worry about capacity; it's just an optimization. But `with_capacity(width)` might be too small for multi-byte, but that's OK, it'll grow. Actually, let me just remove the capacity or set it appropriately. It doesn't matter for correctness. Let me keep it simple.

Hmm, actually, let me reconsider. There might be a subtle issue: what if `spaces` is negative? That would happen if word_chars > width. But can that happen for a justified line (not last line of paragraph)?

For a normal greedy line (not from long-word cutting), the greedy algorithm ensures that word_chars + gaps spaces <= width (since adding another word would exceed). Wait, actually, the greedy ensures that word_chars + (gaps + 1) spaces... no. Let me think.

The greedy rule: a word is added to the current line if `current_len + 1 + word_len <= width`. So when the line is "finalized" (next word doesn't fit), we have `current_len + 1 + next_word_len > width`. But the current line itself has word_chars + (gaps) <= width? Let me see. After adding the last word, current_len = word_chars + gaps spaces... no wait.

Actually, current line = words joined by single spaces. So current_len = word_chars + gaps (number of gaps = n-1). And we know that adding another word would exceed: current_len + 1

Time is up. Stop thinking and write the final answer now.