Let me analyze this task carefully.

I need to implement two functions: `wrap(text, width) -> Vec<String>` and `justify(text, width) -> Vec<String>`.

Lengths are counted in characters (`char`), not bytes. Both functions panic if `width` is 0.

## Wrap

- Paragraphs are separated by one or more blank lines (lines that are empty or contain only whitespace). In the result, paragraphs are separated by exactly one empty string; there are no empty strings at the start or at the end.
- Inside a paragraph, words are separated by any whitespace, line breaks included.
- Lines are filled greedily: a word goes on the current line if the line stays within `width` with one space before the word, otherwise it starts a new line.
- A word longer than `width` starts a new line (unless the current line is empty) and is cut into pieces of `width` characters, each on its own line; the last piece is a normal line that the next words can continue.

## Justify

The same lines as `wrap`, then every line except the last one of each paragraph is widened to exactly `width` characters by adding spaces between its words: the gaps differ by at most one space, and the wider gaps come first. A line with a single word is left as it is.

Let me think about the algorithm.

First, I need to split the text into paragraphs. Paragraphs are separated by one or more blank lines. A blank line is a line that is empty or contains only whitespace.

Let me think about how to split into paragraphs. I'll split the text by lines, then group consecutive non-blank lines into paragraphs.

Actually, let me think more carefully. The text is split into lines. A paragraph is a maximal sequence of non-blank lines. Blank lines separate paragraphs.

Wait, but "words are separated by any whitespace, line breaks included." So within a paragraph, I should treat all whitespace as word separators and just collect words.

Let me think about the approach:

1. Split text into paragraphs. A paragraph is a group of consecutive non-blank lines.
2. For each paragraph, extract the words (split by any whitespace).
3. Apply the wrapping algorithm to the words.
4. Join paragraphs with empty strings.

Let me think about how to detect blank lines. A line is blank if it's empty or contains only whitespace. So I split the text by '\n', and for each line, check if it's blank (all characters are whitespace or the line is empty).

Wait, but what about '\r'? Let me consider that lines might have '\r\n' line endings. Let me handle that by trimming. Actually, let me think about what "line" means here. Let me split by '\n' and then check if the line (possibly with trailing '\r') is blank.

Hmm, let me think about the simplest robust approach. Let me split the text into lines using `str::lines()` which handles both '\n' and '\r\n'. Then a line is blank if `line.trim().is_empty()`.

Actually, `str::lines()` splits on '\n' and removes a trailing '\r'. So that's good for handling line endings.

Let me now think about the paragraph splitting:

```rust
let paragraphs: Vec<Vec<&str>> = text.lines()
    .partition into paragraphs where blank lines separate
```

Let me write:

```rust
fn split_paragraphs(text: &str) -> Vec<Vec<&str>> {
    let mut paragraphs: Vec<Vec<&str>> = Vec::new();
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

Then for each paragraph, I collect words:

```rust
let words: Vec<&str> = paragraph.iter().flat_map(|l| l.split_whitespace()).collect();
```

Now the wrapping algorithm:

```rust
fn wrap_words(words: &[&str], width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut current: Vec<&str> = Vec::new();
    let mut current_len: usize = 0;
    
    for word in words {
        let word_len = word.chars().count();
        if current.is_empty() {
            // Start a new line with this word
            if word_len > width {
                // Cut into pieces of width
                // But wait, the current line is empty, so we start a new line
                // Actually, "A word longer than width starts a new line (unless the current line is empty)"
                // Since current is empty, we just add the word (cut it)
                cut_word_into_pieces(word, width, &mut lines);
            } else {
                current.push(word);
                current_len = word_len;
            }
        } else {
            // current is not empty
            if word_len + 1 + current_len <= width {
                // Add to current line
                current.push(word);
                current_len += word_len + 1;
            } else {
                // Start a new line
                // First, finalize current line
                lines.push(current.join(" "));
                current.clear();
                current_len = 0;
                if word_len > width {
                    cut_word_into_pieces(word, width, &mut lines);
                } else {
                    current.push(word);
                    current_len = word_len;
                }
            }
        }
    }
    if !current.is_empty() {
        lines.push(current.join(" "));
    }
    lines
}
```

Wait, let me re-read the rule about long words:

"A word longer than `width` starts a new line (unless the current line is empty) and is cut into pieces of `width` characters, each on its own line; the last piece is a normal line that the next words can continue."

So if a word is longer than width:
- If the current line is not empty, it starts a new line (i.e., the current line is finalized first).
- Then it's cut into pieces of `width` characters, each on its own line.
- The last piece is a normal line that the next words can continue.

Let me think about `cut_word_into_pieces`:

```rust
fn cut_word_into_pieces(word: &str, width: usize, lines: &mut Vec<String>) {
    let chars: Vec<char> = word.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let piece: String = chars[i..(i + width).min(chars.len())].iter().collect();
        lines.push(piece);
        i += width;
    }
}
```

Hmm wait, but there's a subtlety. Let me re-read: "A word longer than `width` starts a new line (unless the current line is empty) and is cut into pieces of `width` characters, each on its own line; the last piece is a normal line that the next words can continue."

So the pieces are pushed directly to `lines`, not to `current`. The last piece is a "normal line that the next words can continue". This means after cutting, the last piece stays in `lines` and the next word can be appended to it if it fits.

Wait, but if I push pieces directly to `lines`, then the next word won't be able to continue the last piece. Let me re-read.

"the last piece is a normal line that the next words can continue."

So the last piece should be treated like a normal line that words can be added to. Hmm, this is tricky. Let me think.

Actually, I think the idea is: after cutting the word into pieces, all pieces except the last are pushed to `lines`. The last piece is added to `current` so that the next word can continue it (if it fits).

Wait, but that doesn't quite work either. Let me think about the greedy filling.

Let me reconsider. Let me think of the last piece as being on the current line. So:

```rust
fn cut_word_into_pieces(word: &str, width: usize, current: &mut Vec<&str>, current_len: &mut usize, lines: &mut Vec<String>) {
    let chars: Vec<char> = word.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let end = (i + width).min(chars.len());
        let piece: String = chars[i..end].iter().collect();
        if i + width >= chars.len() {
            // Last piece - add to current
            current.push(&piece);
            *current_len += piece.chars().count();
            break;
        } else {
            lines.push(piece);
            i += width;
        }
    }
}
```

Hmm, this is getting complicated. Let me think differently.

Actually, let me reconsider the whole approach. Let me think about what happens with a long word.

Say width = 3, and we have word "abcdefg" (7 chars).

- Current line is empty. We start a new line.
- Cut into pieces of 3: "abc", "def", "g".
- "abc" and "def" are on their own lines.
- "g" is a normal line that the next words can continue.

So after processing "abcdefg", we have lines: ["abc", "def", "g"]. And "g" is the current line.

Now if the next word is "hi" (2 chars), it can be added to "g" since "g" + " " + "hi" = 4 chars > 3. So it starts a new line. Lines: ["abc", "def", "g", "hi"].

Wait, "g" is 1 char, adding "hi" with a space: 1 + 1 + 2 = 4 > 3. So "hi" starts a new line.

If the next word is "x" (1 char), "g" + " " + "x" = 3 <= 3. So it's added: "g x". Lines: ["abc", "def", "g x"].

OK so the last piece is treated as the current line. Let me restructure.

Let me reconsider. I'll maintain `current` as the words on the current line and `current_len` as the length.

Actually, let me reconsider the long word handling. When a word is longer than width and the current line is not empty, we first finalize the current line (push to lines), then start cutting.

When the current line is empty, we just start cutting (the first piece goes to current).

Let me write a cleaner version:

```rust
fn wrap_words(words: &[&str], width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut current: Vec<String> = Vec::new();
    let mut current_len: usize = 0;
    
    for word in words {
        let word_len = word.chars().count();
        
        if word_len > width {
            // Long word: start a new line unless current is empty
            if !current.is_empty() {
                lines.push(current.join(" "));
                current.clear();
                current_len = 0;
            }
            // Cut into pieces
            let chars: Vec<char> = word.chars().collect();
            let mut i = 0;
            while i < chars.len() {
                let end = (i + width).min(chars.len());
                let piece: String = chars[i..end].iter().collect();
                if i + width >= chars.len() {
                    // Last piece - add to current
                    current.push(piece);
                    current_len += piece.chars().count();
                    break;
                } else {
                    lines.push(piece);
                    i += width;
                }
            }
        } else if current.is_empty() {
            current.push(word.to_string());
            current_len = word_len;
        } else {
            // Try to add to current line
            if word_len + 1 + current_len <= width {
                current.push(word.to_string());
                current_len += word_len + 1;
            } else {
                lines.push(current.join(" "));
                current.clear();
                current_len = 0;
                current.push(word.to_string());
                current_len = word_len;
            }
        }
    }
    if !current.is_empty() {
        lines.push(current.join(" "));
    }
    lines
}
```

Wait, there's an issue. When the current line is empty and we have a long word, we cut it and the last piece goes to current. But what if the word is exactly `width`? Then word_len == width, not > width, so it goes to the `current.is_empty()` branch. That's fine.

Let me trace through an example. width = 3, words = ["abcdefg", "hi"].

- word "abcdefg", len 7 > 3. current is empty, so no finalize. Cut: i=0, end=3, piece="abc", i+width=3 < 7, so push "abc" to lines. i=3, end=6, piece="def", i+width=6 < 7, push "def". i=6, end=7, piece="g", i+width=9 >= 7, so push "g" to current, current_len=1. Break.
- word "hi", len 2. Not > width. current is not empty. word_len + 1 + current_len = 2 + 1 + 1 = 4 > 3. So finalize current: lines.push("g"). current cleared. current.push("hi"), current_len=2.
- End. current not empty, push "hi".

Result: ["abc", "def", "g", "hi"]. 

Hmm wait, but "g" was finalized separately from "hi". Let me double check. After "abcdefg", current = ["g"], lines = ["abc", "def"]. Then "hi" doesn't fit with "g" (4 > 3), so "g" is finalized, and "hi" starts new line. Result: ["abc", "def", "g", "hi"]. Correct.

Now let me reconsider the case where the last piece can continue. width = 3, words = ["abcdefg", "x"].

- word "abcdefg", cut into "abc", "def", "g". current = ["g"], lines = ["abc", "def"].
- word "x", len 1. Not > width. current not empty. word_len + 1 + current_len = 1 + 1 + 1 = 3 <= 3. So add to current: current = ["g", "x"], current_len = 3.
- End. Push "g x".

Result: ["abc", "def", "g x"]. Correct, the last piece "g" continued with "x".

Great, the algorithm seems right.

Now let me think about the edge cases.

What if a word is longer than width but the current line is not empty? Let me trace. width = 3, words = ["ab", "abcdefg"].

- word "ab", len 2. current empty, push "ab", current_len = 2.
- word "abcdefg", len 7 > 3. current not empty, finalize: lines.push("ab"). current cleared. Cut "abcdefg": "abc", "def", "g". current = ["g"], current_len = 1. lines = ["ab", "abc", "def"].
- End. Push "g".

Result: ["ab", "abc", "def", "g"]. Correct.

Now, the wrapping. Let me now think about the paragraph separation.

The result should have paragraphs separated by exactly one empty string, no empty strings at start or end.

```rust
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0, "wrap text at {width}");
    let paragraphs = split_paragraphs(text);
    let mut result: Vec<String> = Vec::new();
    for (i, para) in paragraphs.iter().enumerate() {
        let words: Vec<&str> = para.iter().flat_map(|l| l.split_whitespace()).collect();
        let lines = wrap_words(&words, width);
        if i > 0 {
            result.push(String::new());
        }
        result.extend(lines);
    }
    result
}
```

Wait, I need to be careful. If there are no paragraphs (empty text), the result should be empty. Let me check: if text is empty, split_paragraphs returns empty vec, so result is empty. Good.

Now for justify.

## Justify

The same lines as `wrap`, then every line except the last one of each paragraph is widened to exactly `width` characters by adding spaces between its words: the gaps differ by at most one space, and the wider gaps come first. A line with a single word is left as it is.

So for each paragraph, I take the wrapped lines. For each line except the last one of the paragraph, I justify it. The last line of each paragraph is left as is.

Wait, let me re-read: "every line except the last one of each paragraph is widened to exactly `width` characters".

So within a paragraph, all lines except the last are justified. The last line of the paragraph is not justified.

Let me think about how to justify a line. A line has words separated by single spaces. I need to add spaces between words so that the total length is exactly `width`. The gaps differ by at most one space, and the wider gaps come first.

```rust
fn justify_line(words: &[String], width: usize) -> String {
    if words.len() <= 1 {
        return words.join(" ");
    }
    let total_len: usize = words.iter().map(|w| w.chars().count()).sum();
    let num_gaps = words.len() - 1;
    let total_spaces = width - total_len;
    let base_spaces = total_spaces / num_gaps;
    let extra = total_spaces % num_gaps;
    
    let mut result = String::new();
    for (i, word) in words.iter().enumerate() {
        if i > 0 {
            for _ in 0..base_spaces {
                result.push(' ');
            }
            if i <= extra {
                result.push(' ');
            }
        }
        result.push_str(word);
    }
    result
}
```

Wait, "the wider gaps come first". So the first `extra` gaps get one extra space. Let me verify: gaps are between word 0 and 1, word 1 and 2, etc. Gap i is between word i and word i+1. The first `extra` gaps (i from 0 to extra-1) get base_spaces + 1. So for word i (i >= 1), the gap before it is gap i-1. If i-1 < extra, i.e., i <= extra, then it gets an extra space. Yes, that's what I have.

Let me trace. words = ["This", "is", "an", "example", "of"], width = 16. Hmm, let me pick a simpler example.

Actually, let me think about the standard justification. words = ["let", "me", "grow", "up"], width = 11. total_len = 3 + 2 + 4 + 2 = 11. total_spaces = 0. base = 0, extra = 0. Result: "let me grow up". Length 11. Correct.

words = ["ask", "not", "what", "your", "country", "can", "do", "for", "you"], width = 16. Let me not trace this fully.

Let me think about a simpler one. words = ["foo", "bar", "baz"], width = 9. total_len = 3+3+3 = 9. total_spaces = 0. base = 0, extra = 0. "foo bar baz". Length 9. Correct.

words = ["foo", "bar", "baz"], width = 10. total_len = 9. total_spaces = 1. num_gaps = 2. base = 0, extra = 1. Gap 0 gets 1 space, gap 1 gets 0. "foo bar baz" with extra space after foo: "foo  bar baz". Length 10. Correct, wider gap first.

words = ["foo", "bar", "baz", "qux"], width = 13. total_len = 3*4 = 12. total_spaces = 1. num_gaps = 3. base = 0, extra = 1. "foo  bar baz qux". Length 13. Correct.

words = ["foo", "bar", "baz", "qux"], width = 14. total_spaces = 2. base = 0, extra = 2. "foo  bar  baz qux". Length 14. Correct.

words = ["foo", "bar", "baz", "qux", "quux"], width = 17. total_len = 3*5 = 15. total_spaces = 2. num_gaps = 4. base = 0, extra = 2. "foo  bar  baz qux quux". Length 17. Correct.

words = ["foo", "bar", "baz", "qux"], width = 15. total_spaces = 3. num_gaps = 3. base = 1, extra = 0. "foo bar baz qux" with 1 space each: "foo bar baz qux". Wait that's length 15? "foo bar baz qux" = 3+1+3+1+3+1+3 = 15. Yes. Correct.

words = ["foo", "bar", "baz", "qux", "quux", "quuz"], width = 20. total_len = 3*6 = 18. total_spaces = 2. num_gaps = 5. base = 0, extra = 2. "foo  bar  baz qux quux quuz". Length = 18 + 2 = 20. Correct.

OK the justify function looks right.

Now, for the justify function overall:

```rust
pub fn justify(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0, "justify text at {width}");
    let paragraphs = split_paragraphs(text);
    let mut result: Vec<String> = Vec::new();
    for (i, para) in paragraphs.iter().enumerate() {
        let words: Vec<&str> = para.iter().flat_map(|l| l.split_whitespace()).collect();
        let lines = wrap_words(&words, width);
        if i > 0 {
            result.push(String::new());
        }
        // Justify all lines except the last of this paragraph
        let last_idx = lines.len() - 1;
        for (j, line) in lines.iter().enumerate() {
            if j < last_idx {
                let line_words: Vec<&str> = line.split_whitespace().collect();
                result.push(justify_line(&line_words, width));
            } else {
                result.push(line.clone());
            }
        }
    }
    result
}
```

Wait, there's an issue. When I split the line by whitespace to get words, I lose the original word boundaries. But since wrap_words joins with single spaces, the line already has single spaces. So split_whitespace should give back the original words. Let me verify.

In wrap_words, I push words (as strings) to current, and join with " ". So the line is words joined by single spaces. split_whitespace will split them back correctly. Good.

But wait, there's a subtlety with long words. When a word is cut into pieces, the last piece is in current, and other pieces are pushed directly to lines. So a line like "abc" (a piece) is a single word. When justified, a single word line is left as is. Good.

But what about a line that has a piece followed by more words? Like "g x" from earlier. split_whitespace gives ["g", "x"]. Justify: total_len = 1 + 1 = 2, total_spaces = width - 2. That's fine.

Hmm, but wait. There's a subtle issue. Consider a line that is a single piece from a cut word, but it's not the last line of the paragraph. Should it be justified? A single word line is left as is per the rule. So even if it's not the last line, if it has a single word, it's left as is. Good, my justify_line handles that (words.len() <= 1 returns as is).

Let me reconsider. Actually, wait. Let me re-read the justify rule: "every line except the last one of each paragraph is widened to exactly `width` characters by adding spaces between its words... A line with a single word is left as it is."

So a single-word line is left as is (not padded). But what if the single word is shorter than width? It's left as is, not padded to width. OK.

But hold on, what if a line has a single word that is exactly width? Then it's already width. Left as is. Fine.

Now, let me reconsider whether justify should pad to exactly width. "widened to exactly `width` characters". So yes, the result should be exactly width characters. Let me make sure my justify_line produces exactly width.

total_len + total_spaces = total_len + (width - total_len) = width. And total_spaces is distributed as base_spaces * num_gaps + extra. base_spaces * num_gaps + extra = total_spaces. So total spaces added = total_spaces. Total length = width. Good.

But wait, what if width - total_len < 0? That can't happen because wrap_words ensures each line fits within width. Actually, let me double check. In wrap_words, a line is formed by words that fit within width. The last word might make it exactly width or less. So total_len <= width. And for a justified line (not single word), total_len <= width. So total_spaces >= 0. Good.

Hmm, but actually there's a subtle case. What if a single word is longer than width? That can't happen because we cut long words into pieces of width. So each piece is at most width. And a line with a single piece is at most width. Good.

Wait, but what about a line that's a single word of exactly width? Like width = 3, word = "abc". Line = "abc", length 3. Justify: single word, left as is. "abc". Length 3 = width. Good.

Now let me reconsider the panic condition. "Both functions panic if `width` is 0." I use `assert!(width != 0, ...)`. That panics if width is 0. Good.

Let me now think about potential issues with the paragraph splitting and the `lines()` method.

`str::lines()` splits on '\n' and strips a trailing '\r'. So "a\nb" gives ["a", "b"]. "a\r\nb" gives ["a", "b"]. "a\n" gives ["a"]. "" gives []. 

Hmm, wait. Let me double check. `"".lines()` yields nothing. `"a".lines()` yields ["a"]. `"a\n".lines()` yields ["a"]. `"\n".lines()` yields [""]? Let me think. Actually `"\n".lines()` yields one empty string "". And `"\n\n".lines()` yields ["", ""].

Let me check blank line detection. For line "", `line.trim().is_empty()` is true. Good.

Now, what about a paragraph that's just whitespace? Like "   \n". lines() gives ["   "]. trim is empty, so it's a blank line. Good.

Let me reconsider the whole flow with an example.

Example: text = "hello world\nfoo bar", width = 10.

Paragraphs: ["hello world", "foo bar"] — wait, these are lines, but I collect words from all lines in a paragraph.

Actually, split_paragraphs: 
- line "hello world", not blank, current = ["hello world"].
- line "foo bar", not blank, current = ["hello world", "foo bar"].
- End. paragraphs = [["hello world", "foo bar"]].

One paragraph. words = ["hello", "world", "foo", "bar"].

wrap_words with width 10:
- "hello", len 5. current empty, push. current = ["hello"], len 5.
- "world", len 5. Not > width. current not empty. 5 + 1 + 5 = 11 > 10. Finalize: lines = ["hello"]. current = ["world"], len 5.
- "foo", len 3. Not > width. current not empty. 3 + 1 + 5 = 9 <= 10. current = ["world", "foo"], len 9.
- "bar", len 3. Not > width. current not empty. 3 + 1 + 9 = 13 > 10. Finalize: lines = ["hello", "world foo"]. current = ["bar"], len 3.
- End. Push "bar". lines = ["hello", "world foo", "bar"].

Result: ["hello", "world foo", "bar"].

For justify:
- Paragraph 0. lines = ["hello", "world foo", "bar"]. last_idx = 2.
  - j=0: "hello", words = ["hello"]. Single word, left as is. "hello".
  - j=1: "world foo", words = ["world", "foo"]. Justify: total_len = 5 + 3 = 8. total_spaces = 10 - 8 = 2. num_gaps = 1. base = 2, extra = 0. "world  foo". Length 10.
  - j=2: "bar", last line, left as is. "bar".
- Result: ["hello", "world  foo", "bar"].

Hmm, "hello" is a single word, left as is (length 5, not padded). Is that correct? Per the rule, "A line with a single word is left as it is." Yes.

OK this seems reasonable.

Let me reconsider the greedy wrapping once more. "Lines are filled greedily: a word goes on the current line if the line stays within `width` with one space before the word, otherwise it starts a new line."

So the condition is: current_len + 1 + word_len <= width. That's what I have. Good.

Now let me reconsider the long word case once more. "A word longer than `width` starts a new line (unless the current line is empty) and is cut into pieces of `width` characters, each on its own line; the last piece is a normal line that the next words can continue."

Hmm, "starts a new line (unless the current line is empty)". So if the current line is empty, it doesn't start a new line (because it's already at the start of a new line). If the current line is not empty, it starts a new line (finalizing the current).

Then "is cut into pieces of `width` characters, each on its own line". So each piece is on its own line, except the last piece which "is a normal line that the next words can continue".

So the pieces except the last are pushed directly to lines (each on its own line). The last piece is added to current so the next word can continue it.

That's what I implemented. Good.

Wait, but there's a subtle issue. What if the word is exactly `width`? Then word_len == width, not > width. So it's treated as a normal word. It goes on the current line if it fits, otherwise starts a new line. That's correct because a word of exactly width fits on its own line.

What if word_len > width? Then it's cut. Let me make sure the first piece is exactly width. chars[i..i+width] where i+width <= chars.len() for non-last pieces. So yes, each non-last piece is exactly width chars. The last piece is the remainder.

Let me reconsider: for the last piece, `i + width >= chars.len()`, so end = chars.len(). piece = chars[i..chars.len()]. Length = chars.len() - i <= width. Good.

Now, let me reconsider a potential issue: what if width is very small, like width = 1? Then any word of length > 1 is cut into pieces of 1 char each. Let me trace. width = 1, word = "ab".

- word "ab", len 2 > 1. current empty (assuming). Cut: i=0, end=1, piece="a", i+width=1 < 2, push "a" to lines. i=1, end=2, piece="b", i+width=2 >= 2, push "b" to current. Break.
- current = ["b"].

If there's a next word "c", len 1. Not > width. current not empty. 1 + 1 + 1 = 3 > 1. Finalize "b". current = ["c"]. Etc.

Result: ["a", "b", "c"]. Seems right.

Now let me reconsider the panic. The task says "Both functions panic if `width` is 0." I'll use assert. Actually, let me think about whether there could be a division by zero. In justify_line, num_gaps = words.len() - 1. If words.len() <= 1, we return early. So num_gaps >= 1. No division by zero. In wrap_words, no division. OK.

But the panic is specifically required. Let me add the assert.

Actually, let me reconsider. Should I panic with a specific message? The task just says panic. Let me use `assert!(width != 0)`. That's fine.

Hmm, wait. Let me reconsider the message format. The todo! has a specific format. But I'm replacing it. Let me just use a simple assert.

Let me now also reconsider: what about the case where the text has no words but has content? Like text = "   " (only whitespace). Then split_paragraphs returns empty (the line "   " is blank). So result is empty. Good.

Let me reconsider text = "" (empty). split_paragraphs: lines() yields nothing. paragraphs empty. Result empty. Good.

Now let me reconsider the paragraph separation in the result. "In the result, paragraphs are separated by exactly one empty string; there are no empty strings at the start or at the end."

My implementation adds an empty string between paragraphs (i > 0). And no empty string at start (first paragraph doesn't add one) or end (last paragraph doesn't add one). Good.

But wait, what if a paragraph produces zero lines? Can that happen? A paragraph has at least one word (since it's non-blank). So wrap_words produces at least one line. So no empty lines from a paragraph. Good.

Hmm, wait. Actually, let me reconsider. A paragraph is a group of non-blank lines. Each non-blank line has at least one word (after trim). So the paragraph has at least one word. wrap_words produces at least one line. Good.

Let me now write the complete code.

```rust
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0, "wrap text at {width}");
    let paragraphs = split_paragraphs(text);
    let mut result: Vec<String> = Vec::new();
    for (i, para) in paragraphs.iter().enumerate() {
        let words: Vec<&str> = para.iter().flat_map(|l| l.split_whitespace()).collect();
        let lines = wrap_words(&words, width);
        if i > 0 {
            result.push(String::new());
        }
        result.extend(lines);
    }
    result
}

pub fn justify(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0, "justify text at {width}");
    let paragraphs = split_paragraphs(text);
    let mut result: Vec<String> = Vec::new();
    for (i, para) in paragraphs.iter().enumerate() {
        let words: Vec<&str> = para.iter().flat_map(|l| l.split_whitespace()).collect();
        let lines = wrap_words(&words, width);
        if i > 0 {
            result.push(String::new());
        }
        let last_idx = lines.len() - 1;
        for (j, line) in lines.iter().enumerate() {
            if j < last_idx {
                let line_words: Vec<&str> = line.split_whitespace().collect();
                result.push(justify_line(&line_words, width));
            } else {
                result.push(line.clone());
            }
        }
    }
    result
}

fn split_paragraphs(text: &str) -> Vec<Vec<&str>> {
    let mut paragraphs: Vec<Vec<&str>> = Vec::new();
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

fn wrap_words(words: &[&str], width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut current: Vec<String> = Vec::new();
    let mut current_len: usize = 0;

    for word in words {
        let word_len = word.chars().count();

        if word_len > width {
            if !current.is_empty() {
                lines.push(current.join(" "));
                current.clear();
                current_len = 0;
            }
            let chars: Vec<char> = word.chars().collect();
            let mut i = 0;
            while i < chars.len() {
                let end = (i + width).min(chars.len());
                let piece: String = chars[i..end].iter().collect();
                if i + width >= chars.len() {
                    current.push(piece);
                    current_len += piece.chars().count();
                    break;
                } else {
                    lines.push(piece);
                    i += width;
                }
            }
        } else if current.is_empty() {
            current.push(word.to_string());
            current_len = word_len;
        } else {
            if word_len + 1 + current_len <= width {
                current.push(word.to_string());
                current_len += word_len + 1;
            } else {
                lines.push(current.join(" "));
                current.clear();
                current_len = 0;
                current.push(word.to_string());
                current_len = word_len;
            }
        }
    }
    if !current.is_empty() {
        lines.push(current.join(" "));
    }
    lines
}

fn justify_line(words: &[String], width: usize) -> String {
    if words.len() <= 1 {
        return words.join(" ");
    }
    let total_len: usize = words.iter().map(|w| w.chars().count()).sum();
    let num_gaps = words.len() - 1;
    let total_spaces = width - total_len;
    let base_spaces = total_spaces / num_gaps;
    let extra = total_spaces % num_gaps;

    let mut result = String::new();
    for (i, word) in words.iter().enumerate() {
        if i > 0 {

Time is up. Stop thinking and write the final answer now.