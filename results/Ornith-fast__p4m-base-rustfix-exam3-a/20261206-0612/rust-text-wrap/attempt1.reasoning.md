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

First, let me split the text into paragraphs. Paragraphs are separated by blank lines (empty or whitespace-only lines).

Let me think about how to split into paragraphs. I'll split the text by lines, then group consecutive non-blank lines into paragraphs.

Actually, let me think more carefully. "Paragraphs are separated by one or more blank lines (lines that are empty or contain only whitespace)."

So I split the text into lines. A blank line is one that is empty or contains only whitespace. Consecutive lines that are not blank form a paragraph.

Wait, but "Inside a paragraph, words are separated by any whitespace, line breaks included." So within a paragraph, all whitespace (including newlines) is treated as word separators. This means I can just take the whole paragraph text and split on whitespace.

Let me think about the implementation.

```rust
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0, "wrap: width cannot be 0");
    
    // Split into paragraphs
    let paragraphs: Vec<&str> = text
        .lines()
        .fold(Vec::new(), |mut acc, line| {
            if line.trim().is_empty() {
                // blank line separates paragraphs
                acc.push(""); // marker for paragraph break
            } else {
                if let Some(last) = acc.last_mut() {
                    if !last.is_empty() {
                        // append to current paragraph
                        *last = format!("{} {}", last, line);
                    } else {
                        acc.push(line);
                    }
                } else {
                    acc.push(line);
                }
            }
            acc
        });
    
    // Now process each paragraph
    let mut result = Vec::new();
    for para in paragraphs {
        if para.is_empty() {
            continue; // shouldn't happen at start
        }
        // process paragraph
        ...
    }
}
```

Hmm, let me reconsider. Let me use a cleaner approach.

Let me split text into lines first. Then group into paragraphs.

Actually, let me think about the "blank line" concept. A line that is empty or contains only whitespace. But wait, what about a line like "   " (spaces only)? That's a blank line. What about a line with actual content?

Let me reconsider the folding approach:

```rust
let mut paragraphs: Vec<String> = Vec::new();
for line in text.lines() {
    if line.trim().is_empty() {
        // blank line
        paragraphs.push(String::new()); // paragraph separator
    } else {
        if let Some(last) = paragraphs.last_mut() {
            if last.is_empty() {
                // start a new paragraph
                last.push_str(line);
            } else {
                // append to current paragraph
                last.push(' ');
                last.push_str(line);
            }
        } else {
            // no paragraphs yet, create first
            paragraphs.push(line.to_string());
        }
    }
}
```

Wait, there's an issue. If the text starts with blank lines, we'd push empty strings at the start. Let me handle that.

Actually, let me reconsider. Let me push an empty string as a separator marker, then filter out empty paragraphs at the end.

Hmm, but the issue is the first paragraph. Let me trace through:

Text = "hello world\nfoo bar"
- line "hello world": no paragraphs yet, push "hello world". paragraphs = ["hello world"]
- line "foo bar": last is "hello world" (not empty), append. paragraphs = ["hello world foo bar"]

Text = "hello world\n\nfoo bar"
- line "hello world": push "hello world". paragraphs = ["hello world"]
- line "": blank, push "". paragraphs = ["hello world", ""]
- line "foo bar": last is "" (empty), push_str. paragraphs = ["hello world", "foo bar"]

Text = "\n\nhello world"
- line "": blank, push "". paragraphs = [""]
- line "": blank, push "". paragraphs = ["", ""]
- line "hello world": last is "" (empty), push_str. paragraphs = ["", "hello world"]

So we have an empty paragraph at the start. I should filter those out.

Text = "hello world\n\n"
- line "hello world": push. paragraphs = ["hello world"]
- line "": blank, push "". paragraphs = ["hello world", ""]

So we have an empty paragraph at the end. Filter those out.

OK so after building paragraphs, I filter out empty ones.

Now, processing a paragraph. Let me split into words. Since "words are separated by any whitespace, line breaks included", and I've already joined lines with spaces, I can just split on whitespace.

```rust
let words: Vec<&str> = para.split_whitespace().collect();
```

Wait, but I joined lines with spaces, so split_whitespace handles it. Actually, I could have just collected all words directly. But let me keep the paragraph structure for now.

Actually, let me reconsider. Since within a paragraph all whitespace is a separator, I can just collect words. Let me do that.

Actually, let me restructure. Let me collect paragraphs as Vec<Vec<&str>> where each inner vec is the words of a paragraph. Then process each paragraph.

```rust
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0, "width cannot be 0");
    
    // Split into paragraphs, collecting words
    let mut paragraphs: Vec<Vec<&str>> = Vec::new();
    let mut current: Vec<&str> = Vec::new();
    let mut in_paragraph = false;
    
    for line in text.lines() {
        if line.trim().is_empty() {
            // blank line ends current paragraph
            if in_paragraph {
                paragraphs.push(std::mem::take(&mut current));
                in_paragraph = false;
            }
        } else {
            for word in line.split_whitespace() {
                current.push(word);
            }
            in_paragraph = true;
        }
    }
    if in_paragraph {
        paragraphs.push(std::mem::take(&mut current));
    }
    
    // Process each paragraph
    let mut result: Vec<String> = Vec::new();
    for para in paragraphs {
        if !result.is_empty() {
            result.push(String::new()); // paragraph separator
        }
        process_paragraph(&para, width, &mut result);
    }
    
    result
}
```

Wait, but there's a subtlety. The word splitting: "Inside a paragraph, words are separated by any whitespace, line breaks included." So when I split each line with split_whitespace and collect, that's fine. But actually, I should be careful: the blank line detection is based on the line being empty or whitespace-only. And within a paragraph, consecutive lines' words are joined. Using split_whitespace on each line and collecting into `current` works because split_whitespace skips all whitespace including the boundaries.

Hmm wait, but there's a subtle issue. Consider a line that has trailing whitespace. split_whitespace handles that fine. And a blank line is detected by line.trim().is_empty(). Good.

Now, let me think about processing a paragraph.

For a paragraph with words [w0, w1, w2, ...], I need to fill lines greedily.

Let me think about the algorithm for a single paragraph:

```
lines: Vec<String> = []
current_line: Option<String> = None  // or track current line content

for word in words {
    let wlen = word.chars().count();
    if wlen > width {
        // word longer than width
        if current_line is not empty {
            // start new line first
            push current_line to lines
            current_line = empty
        }
        // cut word into pieces of width
        for each piece of the word (chars, length width):
            if this is not the last piece:
                push piece to lines
            else:
                // last piece becomes current line
                current_line = piece
    } else {
        // normal word
        if current_line is empty:
            current_line = word
        else:
            // check if adding word with one space fits
            if current_line.chars().count() + 1 + wlen <= width:
                current_line.push(' ')
                current_line.push_str(word)
            else:
                push current_line to lines
                current_line = word
    }
}
if current_line is not empty:
    push current_line to lines
```

Wait, let me reconsider the "word longer than width" case. "A word longer than width starts a new line (unless the current line is empty) and is cut into pieces of width characters, each on its own line; the last piece is a normal line that the next words can continue."

So if the current line is empty, we don't start a new line (there's nothing to start). We just cut the word and put pieces on their own lines, with the last piece being the current line.

If the current line is not empty, we first push the current line, then start cutting the word.

Let me reconsider: "starts a new line (unless the current line is empty)". So:
- If current line is empty: don't start a new line. Just process the word as pieces.
- If current line is not empty: start a new line (push current line), then process the word as pieces.

And "is cut into pieces of width characters, each on its own line; the last piece is a normal line that the next words can continue."

So the pieces (except the last) go on their own lines. The last piece becomes the current line (ready for continuation).

Let me reconsider my code. When wlen > width:
- If current_line not empty: push it, set current_line to empty.
- Then cut word into pieces. For each piece except the last: push to lines. For the last piece: set current_line = piece.

Let me write the cutting:

```rust
let chars: Vec<char> = word.chars().collect();
let chunks = chars.chunks(width);
let chunk_vec: Vec<&[char]> = chunks.collect();
let num_chunks = chunk_vec.len();
for (i, chunk) in chunk_vec.iter().enumerate() {
    let piece: String = chunk.iter().collect();
    if i < num_chunks - 1 {
        lines.push(piece);
    } else {
        current_line = Some(piece);
    }
}
```

Now for the normal word case, I need to check the length. Let me precompute word lengths or compute on the fly.

Let me reconsider using String for current_line. I'll use Option<String>.

Actually, let me use a cleaner representation. Let me track current_line as a String and a boolean `has_current`.

Let me rewrite:

```rust
fn process_paragraph(words: &[&str], width: usize, lines: &mut Vec<String>) {
    let mut current: Option<String> = None;
    
    let len = |s: &str| s.chars().count();
    
    for &word in words {
        let wlen = len(word);
        if wlen > width {
            // flush current line if not empty
            if current.is_some() {
                lines.push(current.take().unwrap());
            }
            // cut word into pieces
            let chars: Vec<char> = word.chars().collect();
            let chunks: Vec<&[char]> = chars.chunks(width).collect();
            let n = chunks.len();
            for (i, chunk) in chunks.iter().enumerate() {
                let piece: String = chunk.iter().collect();
                if i < n - 1 {
                    lines.push(piece);
                } else {
                    current = Some(piece);
                }
            }
        } else {
            match &current {
                None => {
                    current = Some(word.to_string());
                }
                Some(cur) => {
                    let cur_len = len(cur);
                    if cur_len + 1 + wlen <= width {
                        cur.push(' ');
                        cur.push_str(word);
                    } else {
                        lines.push(cur.clone());
                        current = Some(word.to_string());
                    }
                }
            }
        }
    }
    
    if let Some(cur) = current {
        lines.push(cur);
    }
}
```

Wait, there's a borrow issue. `cur.push(' ')` while matching on `&current`. Let me restructure to avoid borrow checker issues.

```rust
for &word in words {
    let wlen = word.chars().count();
    if wlen > width {
        if current.is_some() {
            lines.push(current.take().unwrap());
        }
        let chars: Vec<char> = word.chars().collect();
        let chunks: Vec<&[char]> = chars.chunks(width).collect();
        let n = chunks.len();
        for (i, chunk) in chunks.into_iter().enumerate() {
            let piece: String = chunk.iter().collect();
            if i < n - 1 {
                lines.push(piece);
            } else {
                current = Some(piece);
            }
        }
    } else {
        match current {
            None => {
                current = Some(word.to_string());
            }
            Some(mut cur) => {
                let cur_len = cur.chars().count();
                if cur_len + 1 + wlen <= width {
                    cur.push(' ');
                    cur.push_str(word);
                    current = Some(cur);
                } else {
                    lines.push(cur);
                    current = Some(word.to_string());
                }
            }
        }
    }
}
```

This should work with the borrow checker since we move `cur` out.

Now, the `len` function - I inlined it. Good.

Now let me think about the edge case where a word is longer than width but width allows... wait, if width is 1, then any word of length > 1 gets cut. A word of length 1 fits. Good.

What if width is 1 and word is "a"? wlen = 1, not > 1, so normal. current is None, so current = "a". Next word "b", wlen=1. cur = "a", cur_len=1. 1 + 1 + 1 = 3 > 1, so push "a", current = "b". Good.

What about a single word longer than width, e.g., "abcdef" with width 3?
- wlen = 6 > 3. current is None, so no flush.
- chunks: "abc", "def". n = 2.
  - i=0: piece "abc", i < 1, push. lines = ["abc"]
  - i=1: piece "def", i == n-1, current = "def".
- End: push current "def". lines = ["abc", "def"].



Now what about a word longer than width when current line is not empty?
E.g., words = ["ab", "cdefgh"], width = 3.
- "ab": wlen=2, not > 3. current None -> current = "ab".
- "cdefgh": wlen=6 > 3. current is Some("ab"), push "ab". lines = ["ab"]. Then chunks: "cde", "fgh". 
  - i=0: "cde" pushed. lines = ["ab", "cde"]
  - i=1: "fgh" -> current = "fgh".
- End: push "fgh". lines = ["ab", "cde", "fgh"].

Hmm, is that right? "A word longer than width starts a new line (unless the current line is empty)". Current line was "ab", not empty, so it starts a new line. Yes, "ab" is pushed first. Then the word "cdefgh" is cut. Correct.

Now let me think about the greedy filling. "Lines are filled greedily: a word goes on the current line if the line stays within width with one space before the word, otherwise it starts a new line."

So current line + " " + word must be <= width. That's cur_len + 1 + wlen <= width. Correct.

Now let me think about justify.

## Justify

"The same lines as wrap, then every line except the last one of each paragraph is widened to exactly width characters by adding spaces between its words: the gaps differ by at most one space, and the wider gaps come first. A line with a single word is left as it is."

So for each line (except the last line of each paragraph), I need to justify it.

Wait, "every line except the last one of each paragraph". So the last line of each paragraph is NOT justified (left as is). All other lines are justified.

To justify a line:
- Get the words on the line.
- If only one word, leave as is.
- Otherwise, distribute spaces. Total width = width. Number of words = k. Number of gaps = k - 1. Total characters in words = sum of word lengths. Remaining = width - sum. Distribute remaining among gaps.

"the gaps differ by at most one space, and the wider gaps come first."

So base = remaining / gaps, extra = remaining % gaps. The first `extra` gaps get base+1 spaces, the rest get base spaces.

Let me think. remaining = width - total_word_chars. gaps = k - 1. base = remaining / gaps. extra = remaining % gaps.

For gap i (0-indexed): if i < extra, spaces = base + 1, else spaces = base.

Let me construct the justified line:

```rust
fn justify_line(words: &[&str], width: usize) -> String {
    let k = words.len();
    if k <= 1 {
        return words[0].to_string(); // single word left as is
    }
    let total_word_chars: usize = words.iter().map(|w| w.chars().count()).sum();
    let gaps = k - 1;
    let remaining = width - total_word_chars;
    let base = remaining / gaps;
    let extra = remaining % gaps;
    
    let mut result = String::new();
    for (i, word) in words.iter().enumerate() {
        if i > 0 {
            let spaces = base + (if i - 1 < extra { 1 } else { 0 });
            for _ in 0..spaces {
                result.push(' ');
            }
        }
        result.push_str(word);
    }
    result
}
```

Wait, but I need to be careful: when I split a line into words, I need to preserve the original words. But after wrapping, the lines are already constructed as strings. So I need to either track the words per line during wrap, or re-split the line.

Hmm. Let me think. The wrap produces lines. For justify, I need the words on each line. I could re-split by whitespace, but that's a bit hacky. Let me instead track the words per line during wrap.

Actually, let me restructure. Let me have wrap produce a structure that includes both the words and the final line. Or, let me compute the words per line in wrap and store them, then use for both wrap output and justify.

Actually, the cleanest approach: have an internal function that produces Vec<Vec<&str>> (words per line), then wrap joins them into strings, and justify formats them.

Let me restructure:

```rust
fn wrap_words(text: &str, width: usize) -> Vec<Vec<&str>> {
    // returns words per line, with paragraph separators handled
}
```

Hmm, but paragraph separators are empty strings in the output, not lines with words. Let me think.

Let me make the internal function return the raw lines (Vec<Vec<&str>>), where each inner vec is the words of a line. Then:
- wrap: for each line, join words with space. But wait, for lines with a single long word (cut), the words... hmm.

Actually, let me reconsider. When a word is cut into pieces, each piece is its own line. So a line could be a single piece like "abc" from "abcdef". If I track words per line, then the line "abc" has words ["abc"]. When I join, I get "abc". Good.

But wait, there's a subtlety. Consider a line that has multiple words. When I join with space, I reconstruct the line. That's fine for wrap output. For justify, I use the words.

But actually, there's a subtle issue with reconstructing lines via join. Let me reconsider. In wrap, the greedy filling might produce a line like "hello world". If I track words ["hello", "world"] and join with " ", I get "hello world". Correct.

But what about a line that is a single word longer than width? E.g., "abcdef" cut into ["abc", "def"]. Each is its own line. Line 1: ["abc"], Line 2: ["def"]. Join: "abc", "def". Correct.

OK so tracking words per line and joining with space works for wrap output. Let me verify there are no cases where join doesn't match. 

Actually, one concern: the greedy filling. When I add a word to current line, I do cur.push(' ') then push_str(word). So the line naturally has single spaces between words. Joining words with " " gives the same result. Good.

So the plan:
1. `wrap_words(text, width) -> Vec<Vec<&str>>`: produces words per line, with paragraph structure.
2. `wrap`: map each line to words.join(" "), insert empty strings between paragraphs.
3. `justify`: for each line, if it's the last line of its paragraph, keep as join. Otherwise, justify.

Let me reconsider the paragraph structure. I'll produce a Vec of "paragraphs", where each paragraph is a Vec<Vec<&str>> (lines, each line is words). Then flatten with empty string separators.

Let me restructure:

```rust
fn build_paragraphs(text: &str, width: usize) -> Vec<Vec<Vec<&str>>> {
    // Vec of paragraphs, each paragraph is Vec of lines, each line is Vec of words
}
```

Hmm, this is getting complex. Let me simplify.

Let me have a function that processes all words into lines, but tracks paragraph boundaries.

Actually, let me just do two passes:
1. Split text into paragraphs (Vec of word-vectors).
2. For each paragraph, produce lines (Vec<Vec<&str>>).

```rust
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0, "width cannot be 0");
    
    let paragraphs = split_paragraphs(text); // Vec<Vec<&str>>
    
    let mut result: Vec<String> = Vec::new();
    for (i, para) in paragraphs.iter().enumerate() {
        if i > 0 {
            result.push(String::new());
        }
        let lines = fill_paragraph(para, width); // Vec<Vec<&str>>
        for line in lines {
            result.push(line.join(" "));
        }
    }
    
    result
}
```

Wait, but there's an issue with borrow: `para` is `&Vec<&str>`, and `fill_paragraph` returns `Vec<Vec<&str>>` borrowing from para. Then I join. That's fine.

Hmm, but `line.join(" ")` where line is `Vec<&str>`. join works on slices of things that can be str. `&str` implements Display? Actually, `<[T]>::join` requires `T: Clone + Borrow<str>`... let me think. Actually `line.join(" ")` where line: Vec<&str> and separator is &str. The join method signature: `pub fn join<Sep>(&self, sep: Sep) -> String where T: Clone + Borrow<Str>, Str: AsRef<[U]>, U: Eq`. Hmm, this might have issues with &str.

Let me just use a manual join or use `.collect::<Vec<_>>().join(" ")`. Actually, `Vec<&str>::join(" ")` should work because &str: Clone + Borrow<str> and str: AsRef<str>. Let me double check.

Actually, I recall that `["a", "b"].join(" ")` works. And `vec_of_str_ref.join(" ")` should work too. Let me just use it.

Actually, to be safe, let me write a helper:

```rust
fn join_words(words: &[&str]) -> String {
    words.iter().cloned().collect::<Vec<_>>().join(" ")
}
```

Or just `words.join(" ")`. Let me test mentally: `words: &[&str]`. `words.join(" ")`. The method is `<[T]>::join`. T = &str. Need `&str: Clone + Borrow<str>`. &str is Clone. &str: Borrow<str>? Yes, `impl Borrow<str> for &str`? Hmm, actually `Borrow` is implemented for `T: ?Sized`... Let me think. There's `impl<T: ?Sized> Borrow<T> for T`. So `impl Borrow<str> for &str`? That would require `&str: ?Sized` which is fine, but is there `impl Borrow<str> for &str`? The blanket impl is `impl<T: ?Sized> Borrow<T> for T`, so `impl Borrow<&str> for &str`. For `Borrow<str> for &str`, we'd need... hmm.

Actually, I think `join` works with `&str` slices. Let me just use a manual approach to be safe:

```rust
let mut s = String::new();
for (i, w) in words.iter().enumerate() {
    if i > 0 { s.push(' '); }
    s.push_str(w);
}
s
```

This is safe and clear. Let me use this.

Now `fill_paragraph`:

```rust
fn fill_paragraph(words: &[&str], width: usize) -> Vec<Vec<&str>> {
    let mut lines: Vec<Vec<&str>> = Vec::new();
    let mut current: Vec<&str> = Vec::new();
    
    for &word in words {
        let wlen = word.chars().count();
        if wlen > width {
            // flush current line
            if !current.is_empty() {
                lines.push(std::mem::take(&mut current));
            }
            // cut word
            let chars: Vec<char> = word.chars().collect();
            let chunks: Vec<&[char]> = chars.chunks(width).collect();
            let n = chunks.len();
            for (i, chunk) in chunks.into_iter().enumerate() {
                let piece: String = chunk.iter().collect();
                if i < n - 1 {
                    lines.push(vec![&piece]); // hmm, need &str
                } else {
                    current.push(&piece);
                }
            }
        } else {
            let cur_len = current.iter().map(|w| w.chars().count()).sum::<usize>();
            if current.is_empty() {
                current.push(word);
            } else if cur_len + 1 + wlen <= width {
                current.push(word);
            } else {
                lines.push(std::mem::take(&mut current));
                current.push(word);
            }
        }
    }
    
    if !current.is_empty() {
        lines.push(current);
    }
    
    lines
}
```

Wait, there's a borrow issue with the cut piece. `piece` is a String, and I create `&piece` which borrows from the loop variable. But I push `&piece` into current or a line, then `piece` is dropped at end of iteration. That's a problem because I'm storing references into a local String.

Let me reconsider. The issue: when cutting a word, the pieces are new strings. I need to store them as owned Strings or as references to something with lifetime >= the return.

Hmm. The return type is `Vec<Vec<&str>>` where `&str` borrows from `words` (the input). But cut pieces are not in `words`; they're new strings.

This is a problem. Let me reconsider the return type.

Option 1: Return `Vec<Vec<String>>` (owned strings). This avoids borrow issues.

Option 2: Store cut pieces elsewhere with proper lifetime.

Let me go with Option 1: `Vec<Vec<String>>`. But then `words` are `&str` and pieces are `String`. Mixed. Let me just convert everything to String.

Actually, let me reconsider. Let me change the whole approach to use owned Strings throughout. It's cleaner given the cutting issue.

Let me redefine:
- `split_paragraphs(text) -> Vec<Vec<String>>` (paragraphs of words, owned).

Hmm, but split_whitespace gives &str borrowing from text. If I want owned, I map to .to_string().

Actually, let me think about whether I even need to track words separately. For justify, I need the words per line. Let me just re-derive them.

Alternative approach: wrap produces `Vec<String>` (the lines). For justify, I re-split each line by whitespace to get words. This is simpler but has a subtle issue: what if a line is empty? The last line of a paragraph isn't empty (it has content). Non-last lines have content too. So re-splitting works.

Wait, but actually, could a justified line have issues with re-splitting? The non-last lines are joined with single spaces, so re-splitting by whitespace gives back the words. The last lines are also joined with single spaces. So re-splitting works fine.

But wait, there's a subtlety with cut words. A cut piece like "abc" is its own line. Re-splitting gives ["abc"]. Good.

Hmm, but actually, let me reconsider. Is there any case where the line content, when re-split, differs from the original words? 

Consider a line from greedy filling: words "hello" and "world" joined as "hello world". Re-split: ["hello", "world"]. Good.

Consider a cut piece: "abc" (from "abcdef"). Re-split: ["abc"]. Good.

So re-splitting the produced lines works. But it feels slightly hacky. Let me think about whether it's correct in all cases.

Actually, there's a cleaner way. Let me track words per line but use owned Strings. Let me just use `Vec<Vec<String>>`.

Let me redefine everything with owned Strings:

```rust
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0, "width cannot be 0");
    
    let paragraphs = split_paragraphs(text); // Vec<Vec<String>>
    
    let mut result: Vec<String> = Vec::new();
    for (i, para) in paragraphs.iter().enumerate() {
        if i > 0 {
            result.push(String::new());
        }
        let lines = fill_paragraph(para, width); // Vec<Vec<String>>
        for line in lines {
            result.push(line.join(" "));
        }
    }
    
    result
}

fn split_paragraphs(text: &str) -> Vec<Vec<String>> {
    let mut paragraphs: Vec<Vec<String>> = Vec::new();
    let mut current: Vec<String> = Vec::new();
    let mut in_paragraph = false;
    
    for line in text.lines() {
        if line.trim().is_empty() {
            if in_paragraph {
                paragraphs.push(std::mem::take(&mut current));
                in_paragraph = false;
            }
        } else {
            for word in line.split_whitespace() {
                current.push(word.to_string());
            }
            in_paragraph = true;
        }
    }
    if in_paragraph {
        paragraphs.push(current);
    }
    
    paragraphs
}

fn fill_paragraph(words: &[String], width: usize) -> Vec<Vec<String>> {
    let mut lines: Vec<Vec<String>> = Vec::new();
    let mut current: Vec<String> = Vec::new();
    
    for word in words {
        let wlen = word.chars().count();
        if wlen > width {
            if !current.is_empty() {
                lines.push(std::mem::take(&mut current));
            }
            let chars: Vec<char> = word.chars().collect();
            let chunks: Vec<&[char]> = chars.chunks(width).collect();
            let n = chunks.len();
            for (i, chunk) in chunks.into_iter().enumerate() {
                let piece: String = chunk.iter().collect();
                if i < n - 1 {
                    lines.push(vec![piece]);
                } else {
                    current.push(piece);
                }
            }
        } else {
            let cur_len: usize = current.iter().map(|w| w.chars().count()).sum();
            if current.is_empty() {
                current.push(word.clone());
            } else if cur_len + 1 + wlen <= width {
                current.push(word.clone());
            } else {
                lines.push(std::mem::take(&mut current));
                current.push(word.clone());
            }
        }
    }
    
    if !current.is_empty() {
        lines.push(current);
    }
    
    lines
}
```

And justify:

```rust
pub fn justify(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0, "width cannot be 0");
    
    let paragraphs = split_paragraphs(text);
    
    let mut result: Vec<String> = Vec::new();
    for (i, para) in paragraphs.iter().enumerate() {
        if i > 0 {
            result.push(String::new());
        }
        let lines = fill_paragraph(para, width);
        let num_lines = lines.len();
        for (j, line) in lines.iter().enumerate() {
            if j < num_lines - 1 {
                // justify
                result.push(justify_line(line, width));
            } else {
                // last line of paragraph, leave as is
                result.push(line.join(" "));
            }
        }
    }
    
    result
}

fn justify_line(words: &[String], width: usize) -> String {
    let k = words.len();
    if k <= 1 {
        return words[0].clone();
    }
    let total_word_chars: usize = words.iter().map(|w| w.chars().count()).sum();
    let gaps = k - 1;
    let remaining = width - total_word_chars;
    let base = remaining / gaps;
    let extra = remaining % gaps;
    
    let mut result = String::new();
    for (i, word) in words.iter().enumerate() {
        if i > 0 {
            let spaces = base + (if (i as usize) - 1 < extra { 1 } else { 0 });
            for _ in 0..spaces {
                result.push(' ');
            }
        }
        result.push_str(word);
    }
    result
}
```

Wait, there's a subtle issue with `line.join(" ")` where line is `&Vec<String>`. `Vec<String>::join(" ")` - the separator is &str " ". join requires T: Clone + Borrow<str> where T = String. String: Clone, String: Borrow<str> (yes, impl Borrow<str> for String). And str: AsRef<str>. So this works. Good.

Let me double-check `line.join(" ")`. `line: &Vec<String>`. Method resolution: `<[String]>::join`. T = String. Signature: `pub fn join<Sep>(&self, sep: Sep) -> String where T: Clone + Borrow<Str>, Str: AsRef<[U]>, U: Eq, Sep: Borrow<Str>`. Here Str = str, U = str. String: Clone + Borrow<str>. sep = " ": &str, Borrow<str>. Works. Good.

Now let me reconsider the panic condition. "Both functions panic if width is 0." I use `assert!(width != 0)`. That panics with a message. Good. But should I use a specific message? The task just says panic. assert is fine. Actually, let me use `assert!(width != 0, "width must be non-zero")` or similar. The todo! messages in the original were "wrap {text:?} at {width}". Let me keep a reasonable panic.

Actually, let me reconsider: what if width is 0, we panic. Good.

Now let me reconsider some edge cases.

Edge case: empty text. `wrap("", 5)`. split_paragraphs: no lines (text.lines() on empty string yields nothing... actually "".lines() yields one empty string? Let me check. "".lines() returns an empty iterator (no elements). Actually, "".lines() yields zero lines. Let me verify: in Rust, `"".lines()` returns an iterator that yields nothing. Yes. So paragraphs is empty. result is empty. wrap returns []. Good.

Edge case: text = "   " (only whitespace). "".lines()... wait "   ".lines() yields ["   "]. line.trim().is_empty() is true. So it's a blank line. in_paragraph is false, so nothing pushed. paragraphs empty. result []. Good.

Edge case: text = "hello". One word. split_paragraphs: ["hello"]. fill_paragraph: wlen=5 <= 5 (width 5). current empty, push "hello". End: lines = [["hello"]]. result = ["hello"]. Good.

Edge case: text = "hello world", width 5. 
- "hello": current empty, push. current = ["hello"].
- "world": cur_len=5. 5+1+5=11 > 5. push ["hello"], current = ["world"].
- End: push ["world"].
- lines = [["hello"], ["world"]]. result = ["hello", "world"]. Good.

justify: 
- Line 0 ["hello"]: not last, justify. k=1, return "hello".
- Line 1 ["world"]: last, leave as is. "world".
- result = ["hello", "world"]. Good.

Edge case: word longer than width. text = "abcdefg", width 3.
- "abcdefg": wlen=7 > 3. current empty, no flush. chunks: "abc", "def", "g". n=3.
  - i=0: "abc", push. lines=[["abc"]]
  - i=1: "def", push. lines=[["abc"],["def"]]
  - i=2: "g", current=["g"]
- End: push ["g"]. lines=[

Time is up. Stop thinking and write the final answer now.