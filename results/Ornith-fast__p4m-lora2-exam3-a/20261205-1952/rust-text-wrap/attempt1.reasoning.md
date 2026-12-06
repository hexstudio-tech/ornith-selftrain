Let me analyze this task carefully.

I need to implement two functions:
1. `wrap(text, width) -> Vec<String>`
2. `justify(text, width) -> Vec<String>`

Lengths are counted in characters (`char`), not bytes. Both functions panic if `width` is 0.

## Wrap

- Paragraphs are separated by one or more blank lines (lines that are empty or contain only whitespace). In the result, paragraphs are separated by exactly one empty string; there are no empty strings at the start or at the end.
- Inside a paragraph, words are separated by any whitespace, line breaks included.
- Lines are filled greedily: a word goes on the current line if the line stays within `width` with one space before the word, otherwise it starts a new line.
- A word longer than `width` starts a new line (unless the current line is empty) and is cut into pieces of `width` characters, each on its own line; the last piece is a normal line that the next words can continue.

## Justify

The same lines as `wrap`, then every line except the last one of each paragraph is widened to exactly `width` characters by adding spaces between its words: the gaps differ by at most one space, and the wider gaps come first. A line with a single word is left as it is.

Let me think about the algorithm.

First, I need to split text into paragraphs. Paragraphs are separated by one or more blank lines. A blank line is a line that is empty or contains only whitespace.

Let me think about how to split into paragraphs. I'll iterate over lines. A paragraph is a maximal sequence of non-blank lines... but wait, words can be separated by line breaks. So within a paragraph, I need to collect all the words (splitting on any whitespace).

Actually, let me reconsider. The text is a sequence of lines. Lines separated by `\n` (or `\r\n`?). Let me think about how to handle line endings. Rust's `str::lines()` handles both `\n` and `\r\n`.

Let me think about the paragraph splitting. A paragraph is separated from another by one or more blank lines. So I collect lines, and when I hit a blank line, I end the current paragraph (if it has content).

Wait, but what about leading/trailing whitespace in the whole text? Let me think.

Let me define:
- Split text into lines.
- Group lines into paragraphs: a paragraph is a maximal run of consecutive non-blank lines. Blank lines separate paragraphs.

Actually, let me reconsider. What if the text has trailing whitespace on lines? Like "hello   \nworld". Is that one paragraph with words "hello" and "world"? Yes, because inside a paragraph, words are separated by any whitespace including line breaks.

But wait, is "hello   " a blank line? No, it contains "hello". So it's a non-blank line.

OK here's my plan:

1. Split text into paragraphs.
2. For each paragraph, extract the words (split on whitespace).
3. Wrap the words into lines.
4. Join paragraphs with empty strings.

Let me think about step 1 more carefully.

```rust
fn split_paragraphs(text: &str) -> Vec<Vec<&str>> {
    let mut paragraphs = Vec::new();
    let mut current = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            // blank line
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

Wait, but there's a subtlety. What about `\r\n` line endings? `str::lines()` handles that. But what about the last line without a newline? `lines()` handles that too.

Hmm, but there's another subtlety. What if the text is empty? Then `lines()` yields nothing, and we get no paragraphs. Good.

What if the text is just whitespace? Then all lines are blank, and we get no paragraphs. Good.

Now step 2: extract words from a paragraph.

```rust
let words: Vec<&str> = paragraph.iter().flat_map(|l| l.split_whitespace()).collect();
```

`split_whitespace` splits on any Unicode whitespace and removes empty strings. 

Now step 3: wrap words into lines.

```rust
fn wrap_words(words: &[&str], width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current_line: Option<String> = None;
    for word in words {
        let word_len = word.chars().count();
        match &current_line {
            None => {
                // start new line
                if word_len > width {
                    // cut into pieces
                    for piece in word.chars().chunks(width) {
                        // ...
                    }
                } else {
                    current_line = Some(word.to_string());
                }
            }
            Some(line) => {
                // try to add word
                let needed = line.chars().count() + 1 + word_len;
                if needed <= width {
                    line.push(' ');
                    line.push_str(word);
                } else {
                    // start new line
                    if word_len > width {
                        // cut into pieces
                    } else {
                        current_line = Some(word.to_string());
                    }
                }
            }
        }
    }
    if let Some(line) = current_line {
        lines.push(line);
    }
    lines
}
```

Wait, I need to be careful about the "word longer than width" case. Let me re-read.

"A word longer than `width` starts a new line (unless the current line is empty) and is cut into pieces of `width` characters, each on its own line; the last piece is a normal line that the next words can continue."

So if a word is longer than width:
- If the current line is empty (i.e., we're at the start), then... hmm, "starts a new line (unless the current line is empty)". So if the current line is empty, it doesn't start a new line? Wait, that's confusing.

Let me re-read. "A word longer than `width` starts a new line (unless the current line is empty)". 

Hmm, I think this means: normally, a word longer than width starts a new line. But if the current line is already empty, then... it just goes on the current line (which is empty, so it's the same as starting a new line). Actually, I think the point is: when we cut a long word into pieces, the pieces go on their own lines. The first piece—should it start a new line or go on the current line?

Let me think about this differently. The phrase "starts a new line (unless the current line is empty)" suggests:
- If current line is not empty: the long word starts a new line (so the current line is finalized, and the long word's pieces start fresh).
- If current line is empty: the long word doesn't start a new line; it just occupies the empty line.

But actually, if the current line is empty, starting a new line vs. staying on the empty line is the same thing. So maybe the parenthetical is just clarifying.

Hmm, wait. Let me think about the cutting. When we cut a word into pieces of `width` characters:
- Each piece (except possibly the last) goes on its own line.
- The last piece is a "normal line that the next words can continue."

So for a word of length L > width:
- Pieces: [0..width), [width..2*width), ..., last piece.
- Each piece except the last goes on its own line.
- The last piece goes on a line that can continue with the next word.

Wait, but what about the first piece? Does it go on the current line or a new line?

Let me reconsider. I think the logic is:

When we encounter a word longer than width:
1. If the current line is non-empty, finalize it (push to lines), then start fresh.
2. Then cut the word into pieces.
3. All pieces except the last go on their own lines.
4. The last piece becomes the current line.

Actually wait, let me reconsider the "unless the current line is empty" part. I think it's about whether to start a new line for the first piece.

Let me think about it as: the long word, when it can't fit, triggers the current line to be finalized (if non-empty). Then the pieces are placed.

Actually, let me reconsider. Let me think about what "starts a new line" means for the first piece.

Case: current line is "abc" (length 3), width is 5, word is "abcdefgh" (length 8).
- The word doesn't fit (3 + 1 + 8 = 12 > 5).
- The word is longer than width.
- It "starts a new line (unless the current line is empty)". Current line is "abc", not empty, so it starts a new line.
- So "abc" is finalized. Then "abcdefgh" is cut into "abcde" and "fg h"... wait, "abcdefgh" cut into pieces of 5: "abcde" and "fgh".
- "abcde" goes on its own line.
- "fgh" is the last piece, goes on a line that can continue.

Case: current line is empty, width is 5, word is "abcdefgh".
- Current line is empty.
- "starts a new line (unless the current line is empty)". Current line is empty, so it does NOT start a new line.
- So "abcdefgh" cut into "abcde" and "fgh".
- "abcde" goes on... the current (empty) line? So current line becomes "abcde".
- "fgh" is the last piece, continues on the same line? So current line becomes "abcde fgh"? 

Hmm, that doesn't seem right. Let me reconsider.

Actually, I think the cutting produces pieces that each go on their own line, EXCEPT the last piece which can continue. Let me re-read once more.

"is cut into pieces of `width` characters, each on its own line; the last piece is a normal line that the next words can continue."

So each piece is on its own line. The last piece is a normal line (meaning it's not a "cut" line, it's a normal line that can have more words added).

So for "abcdefgh" with width 5:
- "abcde" — its own line.
- "fgh" — its own line, but it's a "normal line" so the next word can be added to it.

Wait, but then "each on its own line" and "the last piece is a normal line that the next words can continue" — these seem contradictory unless the last piece is special.

I think the meaning is:
- All pieces except the last are forced onto their own lines (no more words can be added).
- The last piece is on a line, but it's a "normal" line, so the next word can be added to it (following normal greedy wrapping).

So the first piece: does it go on the current line or a new line?

I think: if the current line is non-empty, it's finalized first, then the first piece starts a new line. If the current line is empty, the first piece goes on it (which is the same as a new line).

Actually, since the current line being empty means it's effectively a new line anyway, the "(unless the current line is empty)" clause might be there to handle the edge case where... hmm.

Let me think about it from the implementation perspective. Let me consider the state machine.

Let me define the wrapping more carefully. I'll process words one at a time. State: `current_line` which is the accumulated text of the current line (or None if we're between paragraphs / at start).

For each word:
- Let `wlen = word.chars().count()`.
- If `current_line` is None or empty:
  - If `wlen > width`:
    - Cut word into pieces. All but last go on their own lines. Last piece becomes current_line.
    - Actually, if current_line is None, we start fresh.
  - Else:
    - current_line = word.
- Else (current_line is non-empty):
  - Let `clen = current_line.chars().count()`.
  - If `clen + 1 + wlen <= width`:
    - Add word to current_line (with a space).
  - Else:
    - If `wlen > width`:
      - Finalize current_line.
      - Cut word into pieces. All but last go on their own lines. Last piece becomes current_line.
    - Else:
      - Finalize current_line.
      - current_line = word.

Wait, but there's the "starts a new line (unless the current line is empty)" part. Let me reconsider.

Hmm, when current_line is non-empty and we have a long word, we finalize current_line and start fresh with the pieces. When current_line is empty (None), we just start with the pieces.

But actually, the phrase "starts a new line (unless the current line is empty)" — I think this is describing the behavior of the FIRST piece. Let me reconsider.

Actually, you know what, I bet the intended behavior is simpler than I'm making it. Let me think about it as: when a word is longer than width, we always put it on its own line(s), regardless of the current line. But if the current line already has content, we finalize it first.

Wait, but "unless the current line is empty" — if the current line is empty, we don't start a new line, meaning the first piece goes on the current (empty) line. But that's the same as starting a new line. So the clause is just clarifying that there's no double-newline.

Hmm, actually maybe the clause is about something else. Let me think about a concrete scenario.

Actually, let me reconsider. Maybe the issue is: when we're in the middle of processing and the current line is empty (e.g., right after finalizing a line), and we get a long word. Do we add an extra blank line? No, because the current line is empty.

I think the cleanest interpretation:

When a word longer than width is encountered:
1. If current_line is non-empty, finalize it (push to output).
2. Cut the word into pieces of width.
3. For all pieces except the last, push them as their own lines.
4. Set current_line to the last piece (if there are pieces).

This handles both cases (current line empty or not) uniformly, because if current_line is empty, step 1 does nothing (well, we shouldn't push an empty line).

Wait, but if current_line is empty (None), step 1 should not push anything. Let me make sure. If current_line is None, we skip step 1. If current_line is Some("") (empty string), we also skip step 1 (don't push empty).

Hmm, but can current_line be Some("")? Only if we set it to an empty word, but words are non-empty (split_whitespace removes empties). So current_line is either None or a non-empty string. Let me use Option<String> where None means no current line.

Actually, let me reconsider. Let me use a cleaner approach.

Let me reconsider the whole thing. I'll maintain `current: Option<String>`.

```rust
fn wrap_words(words: &[&str], width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut current: Option<String> = None;
    
    for word in words {
        let wlen = word.chars().count();
        
        match &current {
            Some(cur) => {
                let clen = cur.chars().count();
                if clen + 1 + wlen <= width {
                    // fits
                    let mut s = cur.clone();
                    s.push(' ');
                    s.push_str(word);
                    current = Some(s);
                    continue;
                }
                // doesn't fit
            }
            None => {}
        }
        
        // We're here because the word doesn't fit (or current is None and we need to place it).
        // Wait, no. If current is None, we fall through too. Let me restructure.
    }
}
```

Hmm, this is getting complicated. Let me restructure.

Actually, the issue is: when current is None, we always need to place the word (it fits trivially since width >= 1). When current is Some and the word fits, we add it. When current is Some and the word doesn't fit, we finalize and place.

Let me restructure:

```rust
fn wrap_words(words: &[&str], width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut current: Option<String> = None;
    
    for word in words {
        let wlen = word.chars().count();
        
        // Determine if word fits on current line
        let fits = match &current {
            Some(cur) => cur.chars().count() + 1 + wlen <= width,
            None => true, // always fits on a fresh line
        };
        
        if fits {
            let mut s = current.take().unwrap_or_default();
            if !s.is_empty() {
                s.push(' ');
            }
            s.push_str(word);
            current = Some(s);
        } else {
            // word doesn't fit; finalize current if non-empty
            if let Some(cur) = current.take() {
                lines.push(cur);
            }
            if wlen > width {
                // cut into pieces
                let pieces: Vec<String> = word.chars()
                    .chunks(width)
                    .map(|c| c.collect::<String>())
                    .collect();
                // all but last go on their own lines
                for piece in &pieces[..pieces.len() - 1] {
                    lines.push(piece.clone());
                }
                // last piece becomes current
                current = Some(pieces[pieces.len() - 1].clone());
            } else {
                current = Some(word.to_string());
            }
        }
    }
    
    if let Some(cur) = current.take() {
        lines.push(cur);
    }
    
    lines
}
```

Wait, there's an issue with the `fits` logic when current is None. If current is None, `fits` is true, so we go into the `if fits` branch, take None -> default (empty string), push the word. Good.

But wait, there's a subtle issue. When current is None and we have a long word, `fits` is true (since None => true). So we place the long word on a fresh line via the `if fits` branch. But that doesn't cut it! We need to cut long words.

Hmm, so the logic is wrong for the case where current is None and word is longer than width.

Let me reconsider. The cutting should happen whenever a word is longer than width, regardless of whether it "fits" in the greedy sense.

Let me restructure so that the long-word handling takes precedence.

```rust
fn wrap_words(words: &[&str], width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut current: Option<String> = None;
    
    for word in words {
        let wlen = word.chars().count();
        
        if wlen > width {
            // Long word: finalize current if non-empty, then cut into pieces.
            if let Some(cur) = current.take() {
                lines.push(cur);
            }
            let pieces: Vec<String> = word.chars()
                .chunks(width)
                .map(|c| c.collect::<String>())
                .collect();
            for piece in &pieces[..pieces.len() - 1] {
                lines.push(piece.clone());
            }
            current = Some(pieces[pieces.len() - 1].clone());
        } else {
            // Normal word: try to fit on current line.
            let fits = match &current {
                Some(cur) => cur.chars().count() + 1 + wlen <= width,
                None => true,
            };
            if fits {
                let mut s = current.take().unwrap_or_default();
                if !s.is_empty() {
                    s.push(' ');
                }
                s.push_str(word);
                current = Some(s);
            } else {
                if let Some(cur) = current.take() {
                    lines.push(cur);
                }
                current = Some(word.to_string());
            }
        }
    }
    
    if let Some(cur) = current.take() {
        lines.push(cur);
    }
    
    lines
}
```

Wait, but there's still the "unless the current line is empty" clause. Let me think about when current is None and we get a long word. In my code, `current.take()` returns None, so we don't push anything. Then we cut the word and set current to the last piece. Good, no extra blank line.

But wait, what if current is None and word is long? Then we cut it, all but last go on lines, last becomes current. That seems right.

Hmm, but let me reconsider the "starts a new line (unless the current line is empty)" clause once more. 

I think the clause is specifically about: when the current line is non-empty and we get a long word, we start a new line (finalize current). When the current line is empty... well, current is None means empty, so we don't finalize (nothing to finalize). So the clause is naturally handled.

Actually wait, I realize there might be a subtlety I'm missing. Let me reconsider.

Let me reconsider: "A word longer than width starts a new line (unless the current line is empty)". 

Maybe this means: the long word itself starts a new line. I.e., the first piece goes on a new line. But if the current line is empty, the first piece goes on the current (empty) line.

In my implementation, when current is None and word is long, I cut it and put all but last on lines, last on current. So the first piece is on its own line. That's consistent with "starts a new line".

When current is non-empty and word is long, I finalize current, then cut. So the first piece is on a new line. Consistent.

OK so I think my implementation is correct. But let me double check the "unless the current line is empty" part doesn't cause a different behavior.

Actually, hmm, wait. Let me reconsider. What if current is non-empty, and we get a long word. My code finalizes current, then puts the long word's pieces on new lines. But what if the long word could partially fit on the current line? No, the spec says a word longer than width always gets cut and put on its own lines. It doesn't partially fit.

Let me reconsider with an example. width = 3, words = ["abcde", "f"].
- "abcde": wlen = 5 > 3. current is None. Cut "abcde" into ["abc", "de"]. Push "abc". current = "de".
- "f": wlen = 1. fits? current = "de", clen = 2, 2 + 1 + 1 = 4 > 3. Doesn't fit. Finalize "de". current = "f".
- End: push "f".
- Result: ["abc", "de", "f"].

Hmm, is that right? Let me reconsider. "abcde" cut into pieces of 3: "abc" and "de". "abc" on its own line. "de" is the last piece, a normal line. Then "f" — does it fit on "de"? 2 + 1 + 1 = 4 > 3. No. So "f" goes on a new line. Result: ["abc", "de", "f"]. Seems right.

Another example. width = 5, words = ["abcde", "f"].
- "abcde": wlen = 5, not > 5. fits? current is None => true. current = "abcde".
- "f": wlen = 1. fits? current = "abcde", clen = 5, 5 + 1 + 1 = 7 > 5. Doesn't fit. Finalize "abcde". current = "f".
- End: push "f".
- Result: ["abcde", "f"]. 

Another. width = 5, words = ["abcde", "fg"].
- "abcde": current = "abcde".
- "fg": wlen = 2. fits? 5 + 1 + 2 = 8 > 5. No. Finalize "abcde". current = "fg".
- End: push "fg".
- Result: ["abcde", "fg"]. 

Another. width = 10, words = ["abcde", "fg"].
- "abcde": current = "abcde".
- "fg": fits? 5 + 1 + 2 = 8 <= 10. Yes. current = "abcde fg".
- End: push "abcde fg".
- Result: ["abcde fg"]. 

Now let me reconsider the cutting with Unicode. `word.chars().chunks(width)` — does `chars().chunks()` work? Let me recall. `str::chars()` returns a `Chars` iterator. `.chunks(n)` is a method on iterators (from `itertools`? or std?). Actually, `Iterator::chunks` is not in std. Wait, is it?

Hmm, let me recall. `slice::chunks` exists. For iterators, there's `itertools::chunks`. But in std, I don't think `Iterator::chunks` exists.

Wait, actually, I recall that `Iterator::chunks` might not exist. Let me use a different approach.

I can collect the chars into a Vec<char> and then chunk.

```rust
let chars: Vec<char> = word.chars().collect();
let pieces: Vec<String> = chars.chunks(width)
    .map(|c| c.collect::<String>())
    .collect();
```

`Vec<char>::chunks(width)` works because `Vec<char>` is a slice. Good.

Actually, since lengths are in characters, and I'm using `Vec<char>`, this is correct.

Let me also reconsider: the problem says "Lengths are counted in characters (char), not bytes." So I need to use `.chars().count()` for lengths and chunk by chars. Good.

Now, let me reconsider the paragraph splitting and the overall structure.

```rust
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0, "width must be non-zero");
    // ... 
}
```

Wait, the problem says "Both functions panic if width is 0." So I should panic. Using `assert!(width != 0)` panics with a message. Or I could use `if width == 0 { panic!("...") }`. Let me use assert.

Actually, let me reconsider. `assert!(width != 0)` would panic with "assertion failed: width != 0". That's fine. But maybe a cleaner panic message. Let me just do the assertion.

Now, let me think about the paragraph splitting again. I need to be careful about what counts as a "blank line".

"Paragraphs are separated by one or more blank lines (lines that are empty or contain only whitespace)."

So a blank line is a line that is empty or contains only whitespace. Using `line.trim().is_empty()` checks if the line is empty or all whitespace. But wait, `trim()` trims Unicode whitespace. And `lines()` splits on `\n` and `\r\n`.

Hmm, but there's a subtlety with `\r`. If the text uses `\r\n` line endings, `lines()` strips the `\r`. If the text uses lone `\r`... `lines()` treats `\r` as a line separator too? Let me recall. `str::lines()` splits on `\n`, and strips a trailing `\r` from each line. So "a\rb" would be a single line "a\rb"? No wait.

Let me recall the exact behavior of `str::lines()`:
- It splits the string on `\n`.
- For each resulting line, if it ends with `\r`, the `\r` is removed.

So "a\rb\n" → lines: "a\rb". And "a\r\nb" → lines: "a", "b". And "a\nb" → lines: "a", "b".

Hmm, so a lone `\r` in the middle of a line is not a separator. That's probably fine for this task.

Actually, wait. Let me reconsider. The problem says "lines that are empty or contain only whitespace". Whitespace includes `\r`, `\n`, `\t`, space, etc. But since we've already split on `\n`, the lines won't contain `\n`. They might contain `\r` (if lone `\r`). And `trim()` would trim those.

OK let me just use `lines()` and `trim()`.

Now, let me reconsider the word extraction. Inside a paragraph, words are separated by any whitespace. `split_whitespace` handles that.

But wait, there's a subtle issue. What if a paragraph line has leading/trailing whitespace? Like "  hello  ". `split_whitespace` handles that, giving ["hello"]. Good.

Now, let me reconsider the overall flow:

```rust
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0, "width must be non-zero");
    
    let mut result: Vec<String> = Vec::new();
    
    // Split into paragraphs
    let mut current_paragraph: Vec<&str> = Vec::new();
    let flush_paragraph = |paragraph: &mut Vec<&str>| -> Option<Vec<&str>> {
        if paragraph.is_empty() {
            None
        } else {
            Some(std::mem::take(paragraph))
        }
    };
    
    for line in text.lines() {
        if line.trim().is_empty() {
            if let Some(paragraph) = flush_paragraph(&mut current_paragraph) {
                let words: Vec<&str> = paragraph.iter().flat_map(|l| l.split_whitespace()).collect();
                let wrapped = wrap_words(&words, width);
                if !result.is_empty() {
                    result.push(String::new()); // paragraph separator
                }
                result.extend(wrapped);
            }
        } else {
            current_paragraph.push(line);
        }
    }
    if let Some(paragraph) = flush_paragraph(&mut current_paragraph) {
        let words: Vec<&str> = paragraph.iter().flat_map(|l| l.split_whitespace()).collect();
        let wrapped = wrap_words(&words, width);
        if !result.is_empty() {
            result.push(String::new());
        }
        result.extend(wrapped);
    }
    
    result
}
```

Hmm, the closure with `std::mem::take` might be tricky. Let me just inline it.

Actually, let me reconsider. The empty string separator: "paragraphs are separated by exactly one empty string". So between paragraphs, there's exactly one empty string. And "there are no empty strings at the start or at the end."

So if I have paragraphs P1, P2, P3, the result is:
[P1 lines..., "", P2 lines..., "", P3 lines...]

So I push an empty string before each paragraph except the first. My code does `if !result.is_empty() { result.push(String::new()); }` before extending with the paragraph's lines. That works because after the first paragraph, result is non-empty, so subsequent paragraphs get a separator.

But wait, what if a paragraph wraps to zero lines? That can't happen because a paragraph has at least one word (since it's non-empty and has non-blank lines). Actually, could a paragraph have words but wrap to zero lines? No, if there's at least one word, there's at least one line.

Hmm wait, but actually, could `wrap_words` return empty? Only if `words` is empty. And `words` is empty only if the paragraph has no words. But a paragraph is only created from non-blank lines, which have at least one word. So `words` is non-empty, and `wrap_words` returns at least one line. Good.

Wait, actually, let me reconsider. A non-blank line has at least one non-whitespace character, so `split_whitespace` returns at least one word. So yes, `words` is non-empty.

Now let me reconsider the `justify` function.

"The same lines as wrap, then every line except the last one of each paragraph is widened to exactly width characters by adding spaces between its words: the gaps differ by at most one space, and the wider gaps come first. A line with a single word is left as it is."

So for each line in a paragraph (except the last line of the paragraph), if it has more than one word, we pad it to exactly `width` by distributing spaces between words. The gaps differ by at most one space, and wider gaps come first.

For a line with a single word, leave it as is (no padding).

For the last line of a paragraph, leave it as is (no padding).

Wait, "every line except the last one of each paragraph". So the last line of each paragraph is not justified. And single-word lines are not justified.

Let me think about the justification algorithm.

Given a line with words [w1, w2, ..., wn] (n >= 2), and current length L = sum of word lengths. We need to add (width - L) spaces in the (n-1) gaps.

Number of gaps = n - 1.
Total spaces to add = width - L.
Each gap gets at least floor(total / gaps) spaces.
The first (total mod gaps) gaps get one extra space.

Wait, "the wider gaps come first". So the gaps that get the extra space are the earlier ones.

Let me compute:
- `total_spaces = width - L`
- `gaps = n - 1`
- `base = total_spaces / gaps`
- `extra = total_spaces % gaps`
- The first `extra` gaps get `base + 1` spaces, the rest get `base` spaces.

Then the line is: w1 + (base+1 or base spaces) + w2 + ... + wn.

Let me verify: total spaces = extra * (base + 1) + (gaps - extra) * base = extra * base + extra + gaps * base - extra * base = extra + gaps * base = total_spaces. Good.

And the line length = L + total_spaces = L + (width - L) = width. Good.

Let me implement:

```rust
fn justify_line(line: &str, width: usize) -> String {
    let words: Vec<&str> = line.split_whitespace().collect();
    if words.len() <= 1 {
        return line.to_string();
    }
    let content_len: usize = words.iter().map(|w| w.chars().count()).sum();
    let total_spaces = width - content_len;
    let gaps = words.len() - 1;
    let base = total_spaces / gaps;
    let extra = total_spaces % gaps;
    
    let mut result = String::new();
    for (i, word) in words.iter().enumerate() {
        if i > 0 {
            let spaces = base + if i - 1 < extra { 1 } else { 0 };
            for _ in 0..spaces {
                result.push(' ');
            }
        }
        result.push_str(word);
    }
    result
}
```

Wait, I need to double check the "wider gaps come first" logic. The first `extra` gaps get `base + 1`. Gap index `i-1` (for word index `i`). So for `i` from 1 to n-1, gap index is `i-1` from 0 to n-2. The first `extra` gaps (indices 0 to extra-1) get base+1. So `if i - 1 < extra { base + 1 } else { base }`. That's what I have. Good.

Now, the justify function:

```rust
pub fn justify(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0, "width must be non-zero");
    
    let wrapped = wrap(text, width);
    
    // Now justify each line except the last of each paragraph.
    // But how do I know which lines are the last of a paragraph?
    // The paragraphs are separated by empty strings.
    
    let mut result = Vec::new();
    let mut in_first_line_of_paragraph = true;
    for line in &wrapped {
        if line.is_empty() {
            result.push(String::new());
            in_first_line_of_paragraph = true;
        } else {
            if in_first_line_of_paragraph {
                in_first_line_of_paragraph = false;
                result.push(line.clone()); // first line of paragraph, not justified
            } else {
                // Not the first line. But is it the last? We don't know yet.
                // Hmm, need to look ahead.
            }
        }
    }
}
```

Hmm, the issue is knowing which line is the last of a paragraph. Let me think differently.

Actually, I can restructure. Let me process the wrapped result, splitting into paragraphs (by empty strings), and for each paragraph, justify all lines except the last.

```rust
pub fn justify(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0, "width must be non-zero");
    
    let wrapped = wrap(text, width);
    
    let mut result: Vec<String> = Vec::new();
    let mut para_start = 0;
    for (i, line) in wrapped.iter().enumerate() {
        if line.is_empty() {
            // paragraph is wrapped[para_start..i]
            justify_paragraph(&wrapped[para_start..i], width, &mut result);
            result.push(String::new());
            para_start = i + 1;
        }
    }
    // last paragraph
    justify_paragraph(&wrapped[para_start..], width, &mut result);
    
    result
}

fn justify_paragraph(paragraph: &[String], width: usize, result: &mut Vec<String>) {
    let n = paragraph.len();
    for (i, line) in paragraph.iter().enumerate() {
        if i < n - 1 {
            // not the last line of paragraph
            let words: Vec<&str> = line.split_whitespace().collect();
            if words.len() > 1 {
                result.push(justify_line(line, width));
            } else {
                result.push(line.clone());
            }
        } else {
            // last line of paragraph, leave as is
            result.push(line.clone());
        }
    }
}
```

Wait, but there's a subtlety. The `wrap` function returns paragraphs separated by empty strings. So `wrapped` looks like:
[P1L1, P1L2, ..., "", P2L1, ..., "", P3L1, ...]

So splitting by empty strings gives the paragraphs. My loop does that. Good.

But wait, what if `wrap` returns an empty vector (empty input)? Then `wrapped` is empty, `para_start = 0`, the loop doesn't execute, and we call `justify_paragraph(&wrapped[0..], ...)` = `justify_paragraph(&[], ...)`. That pushes nothing. Result is empty. Good.

Let me double-check the edge cases.

Actually, wait. Let me reconsider whether I should call `wrap` inside `justify`. The problem says "The same lines as wrap". So yes, justify

Time is up. Stop thinking and write the final answer now.