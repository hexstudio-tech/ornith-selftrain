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

Let me think about the implementation.

First, let me split the text into paragraphs. Paragraphs are separated by one or more blank lines. A blank line is a line that is empty or contains only whitespace.

Let me think about how to split into paragraphs. I'll iterate over the lines, and group non-blank lines together.

Wait, but "words are separated by any whitespace, line breaks included." So within a paragraph, I should split by whitespace.

Let me think about the algorithm:

1. Split text into paragraphs.
2. For each paragraph, split into words (by whitespace).
3. For each paragraph, wrap the words into lines.
4. Join paragraphs with empty strings.

Let me think about the wrapping algorithm.

```
fn wrap_paragraph(words: &[&str], width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current_line = String::new();
    
    for word in words {
        let word_chars = word.chars().count();
        
        if current_line.is_empty() {
            // Start a new line with this word
            if word_chars > width {
                // Cut into pieces of width
                for piece in word.chars().chunks(width) {
                    // ...
                }
            } else {
                current_line.push_str(word);
            }
        } else {
            // Try to add word to current line
            if current_line.chars().count() + 1 + word_chars <= width {
                current_line.push(' ');
                current_line.push_str(word);
            } else {
                // Start a new line
                lines.push(current_line);
                current_line = String::new();
                if word_chars > width {
                    // Cut into pieces
                    for piece in word.chars().chunks(width) {
                        // ...
                    }
                } else {
                    current_line.push_str(word);
                }
            }
        }
    }
    
    if !current_line.is_empty() {
        lines.push(current_line);
    }
    
    lines
}
```

Wait, let me reconsider the "word longer than width" case.

"A word longer than `width` starts a new line (unless the current line is empty) and is cut into pieces of `width` characters, each on its own line; the last piece is a normal line that the next words can continue."

So if a word is longer than width:
- If the current line is empty, start a new line (which is the current line).
- Otherwise, start a new line (push the current line to results, start fresh).
- Then cut the word into pieces of `width` characters, each on its own line.
- The last piece is a normal line that the next words can continue.

Let me think about this more carefully with an example.

Suppose width = 3, and words = ["abcdef", "gh"].

- word = "abcdef", current_line is empty. So we start a new line. word_chars = 6 > 3. Cut into pieces of 3: "abc", "def". Each on its own line.
  - lines = ["abc", "def"]
  - current_line = "def" (the last piece, which is a normal line that next words can continue)
- word = "gh", current_line = "def" is not empty. Try to add: "def".chars().count() + 1 + "gh".chars().count() = 3 + 1 + 2 = 6 > 3. So start a new line.
  - lines = ["abc", "def", "gh"]
  - current_line = "gh"
- End. current_line = "gh" is not empty. lines = ["abc", "def", "gh"]

Hmm wait, but the last piece "def" is a normal line that next words can continue. So when we process "gh", we try to add it to "def". Since it doesn't fit, we start a new line with "gh".

Let me reconsider. When we cut "abcdef" into "abc" and "def", the "def" is the last piece and becomes current_line. Then "gh" tries to join "def".

OK so my algorithm seems right. Let me refine.

Actually, let me reconsider the cutting. When we cut a word into pieces, each piece (except possibly the last) is on its own line. The last piece becomes current_line.

Let me write this more carefully:

```
fn add_word_to_lines(lines: &mut Vec<String>, current_line: &mut String, word: &str, width: usize) {
    let word_chars = word.chars().count();
    
    if current_line.is_empty() {
        if word_chars > width {
            // Cut into pieces
            let chars: Vec<char> = word.chars().collect();
            let pieces = chars.chunks(width);
            let mut piece_iter = pieces.peekable();
            while let Some(piece) = piece_iter.next() {
                if piece_iter.peek().is_some() {
                    // Not the last piece, push as its own line
                    let s: String = piece.iter().collect();
                    lines.push(s);
                } else {
                    // Last piece, make it current_line
                    let s: String = piece.iter().collect();
                    *current_line = s;
                }
            }
        } else {
            *current_line = word.to_string();
        }
    } else {
        // Try to add word to current line
        if current_line.chars().count() + 1 + word_chars <= width {
            current_line.push(' ');
            current_line.push_str(word);
        } else {
            // Start a new line
            lines.push(current_line.clone());
            *current_line = String::new();
            // Now process the word on the empty line
            add_word_to_lines(lines, current_line, word, width);
        }
    }
}
```

Hmm, this is getting recursive. Let me think again.

Actually, when we start a new line because the word doesn't fit, the current_line becomes empty, and then we process the word on the empty line. So the recursion makes sense.

But wait, there's a subtlety. When the word is cut into pieces, the last piece becomes current_line. Then the next word tries to join it. Let me re-examine.

Actually, let me reconsider. Let me handle the case where current_line is empty and word is longer than width.

Let me rewrite without recursion:

```
fn wrap_paragraph(words: &[String], width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut current_line: Option<String> = None;
    
    for word in words {
        let word_chars = word.chars().count();
        
        match &current_line {
            None => {
                // Start a new line with this word
                if word_chars > width {
                    let chars: Vec<char> = word.chars().collect();
                    let chunks: Vec<&[char]> = chars.chunks(width).collect();
                    for (i, chunk) in chunks.iter().enumerate() {
                        if i + 1 < chunks.len() {
                            let s: String = chunk.iter().collect();
                            lines.push(s);
                        } else {
                            let s: String = chunk.iter().collect();
                            current_line = Some(s);
                        }
                    }
                } else {
                    current_line = Some(word.clone());
                }
            }
            Some(cur) => {
                if cur.chars().count() + 1 + word_chars <= width {
                    current_line = Some(format!("{} {}", cur, word));
                } else {
                    lines.push(cur.clone());
                    current_line = None;
                    // Process word on empty line
                    if word_chars > width {
                        let chars: Vec<char> = word.chars().collect();
                        let chunks: Vec<&[char]> = chars.chunks(width).collect();
                        for (i, chunk) in chunks.iter().enumerate() {
                            if i + 1 < chunks.len() {
                                let s: String = chunk.iter().collect();
                                lines.push(s);
                            } else {
                                let s: String = chunk.iter().collect();
                                current_line = Some(s);
                            }
                        }
                    } else {
                        current_line = Some(word.clone());
                    }
                }
            }
        }
    }
    
    if let Some(cur) = current_line {
        lines.push(cur);
    }
    
    lines
}
```

This looks reasonable. Let me trace through the example again.

width = 3, words = ["abcdef", "gh"].

- word = "abcdef", current_line = None. word_chars = 6 > 3. chunks = ["abc", "def"]. i=0: push "abc". i=1: current_line = "def".
  - lines = ["abc"], current_line = "def"
- word = "gh", current_line = Some("def"). cur.chars().count() = 3. 3 + 1 + 2 = 6 > 3. So lines.push("def"), current_line = None. word_chars = 2 <= 3. current_line = "gh".
  - lines = ["abc", "def"], current_line = "gh"
- End. current_line = Some("gh"). lines.push("gh").
  - lines = ["abc", "def", "gh"]

Good.

Now let me think about the paragraph splitting.

Paragraphs are separated by one or more blank lines. A blank line is a line that is empty or contains only whitespace.

So I need to split the text into lines, then group non-blank lines into paragraphs.

Wait, but "words are separated by any whitespace, line breaks included." So within a paragraph, I split by whitespace. But across paragraph boundaries, the words are in different paragraphs.

Let me think. If I have:
```
hello world

foo bar
```

This is two paragraphs: "hello world" and "foo bar".

If I have:
```
hello
world
```

This is one paragraph: "hello world" (line breaks are just whitespace).

So the algorithm is:
1. Split text into lines.
2. Group consecutive non-blank lines into paragraphs. A blank line ends the current paragraph.
3. For each paragraph, join the lines with spaces (or just split by whitespace) into words.
4. Wrap each paragraph.

Actually, since words are separated by any whitespace including line breaks, I can just split the paragraph by whitespace. But I need to determine paragraph boundaries first.

Let me think about how to split into paragraphs. I'll iterate over lines. A line is blank if it's empty or contains only whitespace. When I encounter a non-blank line, I start (or continue) a paragraph. When I encounter a blank line, I end the current paragraph (if any).

Wait, but what about leading/trailing whitespace in the text? Let me think.

If the text is "  hello world  ", is that one paragraph? The lines would be ["  hello world  "]. This is a non-blank line (contains non-whitespace). So it's one paragraph with words "hello" and "world".

If the text is "\n\nhello\n\n", the lines are ["", "", "hello", ""]. The first two are blank, then "hello" is non-blank (one paragraph), then "" is blank. So one paragraph "hello".

Let me think about the output format. Paragraphs are separated by exactly one empty string. So if there are two paragraphs, the output is [paragraph1_line1, paragraph1_line2, ..., "", paragraph2_line1, ...].

Let me code the paragraph splitting:

```
fn split_paragraphs(text: &str) -> Vec<Vec<String>> {
    let mut paragraphs: Vec<Vec<String>> = Vec::new();
    let mut current: Vec<String> = Vec::new();
    
    for line in text.lines() {
        if line.trim().is_empty() {
            // Blank line
            if !current.is_empty() {
                paragraphs.push(current);
                current = Vec::new();
            }
        } else {
            current.push(line.to_string());
        }
    }
    
    if !current.is_empty() {
        paragraphs.push(current);
    }
    
    paragraphs
}
```

Then for each paragraph, I join the lines and split by whitespace into words.

Actually, I can just use `text.split_whitespace()` on the joined paragraph. But let me think about whether that's equivalent.

For a paragraph, I have a list of lines. I join them with spaces, then split by whitespace. That's equivalent to just collecting all the words from all lines.

Actually, `split_whitespace()` handles multiple spaces, tabs, etc. So I can do:

```
let paragraph_text: String = paragraph_lines.join(" ");
let words: Vec<&str> = paragraph_text.split_whitespace().collect();
```

Or I can just collect words from each line.

Hmm, let me think about whether joining with space then split_whitespace is correct. If a line is "hello world" and the next is "foo bar", joining gives "hello world foo bar", split_whitespace gives ["hello", "world", "foo", "bar"]. Good.

But what if a word is split across lines with a hyphen? Like "hello-\nworld"? Then joining gives "hello- world", split_whitespace gives ["hello-", "world"]. Hmm, that's probably the intended behavior since line breaks are just whitespace.

Actually wait, let me reconsider. The task says "Inside a paragraph, words are separated by any whitespace, line breaks included." So yes, line breaks are just separators. So "hello-\nworld" would be two words "hello-" and "world".

OK let me use split_whitespace on the joined paragraph.

Actually, I realize I should be careful. Let me just collect all words from the paragraph lines using split_whitespace.

Let me now think about the justify function.

## Justify

"The same lines as `wrap`, then every line except the last one of each paragraph is widened to exactly `width` characters by adding spaces between its words: the gaps differ by at most one space, and the wider gaps come first. A line with a single word is left as it is."

So for each line except the last line of each paragraph, I need to justify it.

Let me think. A line has some words. I need to add spaces between them so that the total length is exactly `width`.

The gaps differ by at most one space, and the wider gaps come first.

Let me think about the algorithm. If a line has `n` words, there are `n-1` gaps. The total number of characters in the words is `word_chars`. The number of spaces to add is `width - word_chars`. These spaces are distributed among the `n-1` gaps.

`base_spaces = (width - word_chars) / (n - 1)`
`extra_spaces = (width - word_chars) % (n - 1)`

So the first `extra_spaces` gaps get `base_spaces + 1` spaces, and the rest get `base_spaces` spaces.

Wait, let me double check. "the gaps differ by at most one space, and the wider gaps come first." So the wider gaps (with more spaces) come first. So the first `extra_spaces` gaps get `base_spaces + 1`, and the rest get `base_spaces`. Yes.

Let me code this:

```
fn justify_line(words: &[String], width: usize) -> String {
    if words.len() <= 1 {
        return words[0].clone();
    }
    
    let word_chars: usize = words.iter().map(|w| w.chars().count()).sum();
    let total_spaces = width - word_chars;
    let gaps = words.len() - 1;
    let base_spaces = total_spaces / gaps;
    let extra_spaces = total_spaces % gaps;
    
    let mut result = String::new();
    for (i, word) in words.iter().enumerate() {
        if i > 0 {
            let spaces = base_spaces + if i - 1 < extra_spaces { 1 } else { 0 };
            for _ in 0..spaces {
                result.push(' ');
            }
        }
        result.push_str(word);
    }
    
    result
}
```

Wait, I need to be careful. Let me reconsider. The gaps are between words. Gap 0 is between word 0 and word 1. Gap i is between word i and word i+1.

For word i (i > 0), the gap before it is gap i-1. Gap i-1 gets base_spaces + 1 if i-1 < extra_spaces.

So `spaces = base_spaces + if (i - 1) < extra_spaces { 1 } else { 0 }`. Yes, that's what I have.

Now, I need to keep track of which lines are the "last line of each paragraph". 

Let me think about how to structure this. I'll compute the wrap for each paragraph, then for each paragraph, justify all lines except the last.

Let me restructure:

```
pub fn justify(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0, "justify {text:?} at {width}");
    
    let paragraphs = split_paragraphs(text);
    let mut result: Vec<String> = Vec::new();
    
    for (pi, paragraph) in paragraphs.iter().enumerate() {
        if pi > 0 {
            result.push(String::new());
        }
        
        // Collect words
        let words: Vec<String> = paragraph.iter().flat_map(|l| l.split_whitespace()).map(|s| s.to_string()).collect();
        
        // Wrap
        let lines = wrap_paragraph(&words, width);
        
        // Justify all but the last line
        for (li, line) in lines.iter().enumerate() {
            if li + 1 < lines.len() {
                // Justify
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

Hmm wait, but I need to be careful about the "last line of each paragraph". The last line of the paragraph is the last element of `lines`. So all lines except the last are justified.

But wait, there's a subtlety with the justify_line function. When I split the line by whitespace to get words, I lose the original spacing. But since the line was created by wrap, the words are separated by single spaces (except for the cut words which have no spaces). So split_whitespace should give the correct words.

Actually, let me reconsider. In wrap_paragraph, when I add a word to a line, I use format!("{} {}", cur, word), which adds a single space. And for cut words, the pieces are pushed as separate lines. So the lines have words separated by single spaces. Good.

But wait, there's an issue. When I justify a line, I split by whitespace to get words, then re-justify. But the cut words are on their own lines, so they're single "words" in the line. When justified, a single word line is left as is. Good.

Let me reconsider the whole thing. Let me re-examine the wrap function to make sure it produces the right lines.

Actually, let me reconsider whether I should reuse the wrap logic. Let me make wrap_paragraph return the lines, and then justify uses those lines.

Let me also double-check the panic condition. "Both functions panic if `width` is 0." So I need `assert!(width != 0)` or similar.

Let me now write the complete code.

```rust
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0, "wrap {text:?} at {width}");
    
    let paragraphs = split_paragraphs(text);
    let mut result: Vec<String> = Vec::new();
    
    for (pi, paragraph) in paragraphs.iter().enumerate() {
        if pi > 0 {
            result.push(String::new());
        }
        
        let words: Vec<String> = paragraph.iter().flat_map(|l| l.split_whitespace()).map(|s| s.to_string()).collect();
        
        let lines = wrap_paragraph(&words, width);
        
        result.extend(lines);
    }
    
    result
}

pub fn justify(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0, "justify {text:?} at {width}");
    
    let paragraphs = split_paragraphs(text);
    let mut result: Vec<String> = Vec::new();
    
    for (pi, paragraph) in paragraphs.iter().enumerate() {
        if pi > 0 {
            result.push(String::new());
        }
        
        let words: Vec<String> = paragraph.iter().flat_map(|l| l.split_whitespace()).map(|s| s.to_string()).collect();
        
        let lines = wrap_paragraph(&words, width);
        
        for (li, line) in lines.iter().enumerate() {
            if li + 1 < lines.len() {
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

And the helper functions:

```rust
fn split_paragraphs(text: &str) -> Vec<Vec<String>> {
    let mut paragraphs: Vec<Vec<String>> = Vec::new();
    let mut current: Vec<String> = Vec::new();
    
    for line in text.lines() {
        if line.trim().is_empty() {
            if !current.is_empty() {
                paragraphs.push(current);
                current = Vec::new();
            }
        } else {
            current.push(line.to_string());
        }
    }
    
    if !current.is_empty() {
        paragraphs.push(current);
    }
    
    paragraphs
}

fn wrap_paragraph(words: &[String], width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut current_line: Option<String> = None;
    
    for word in words {
        let word_chars = word.chars().count();
        
        match &current_line {
            None => {
                if word_chars > width {
                    let chars: Vec<char> = word.chars().collect();
                    let chunks: Vec<&[char]> = chars.chunks(width).collect();
                    for (i, chunk) in chunks.iter().enumerate() {
                        if i + 1 < chunks.len() {
                            let s: String = chunk.iter().collect();
                            lines.push(s);
                        } else {
                            let s: String = chunk.iter().collect();
                            current_line = Some(s);
                        }
                    }
                } else {
                    current_line = Some(word.clone());
                }
            }
            Some(cur) => {
                if cur.chars().count() + 1 + word_chars <= width {
                    current_line = Some(format!("{} {}", cur, word));
                } else {
                    lines.push(cur.clone());
                    current_line = None;
                    if word_chars > width {
                        let chars: Vec<char> = word.chars().collect();
                        let chunks: Vec<&[char]> = chars.chunks(width).collect();
                        for (i, chunk) in chunks.iter().enumerate() {
                            if i + 1 < chunks.len() {
                                let s: String = chunk.iter().collect();
                                lines.push(s);
                            } else {
                                let s: String = chunk.iter().collect();
                                current_line = Some(s);
                            }
                        }
                    } else {
                        current_line = Some(word.clone());
                    }
                }
            }
        }
    }
    
    if let Some(cur) = current_line {
        lines.push(cur);
    }
    
    lines
}

fn justify_line(words: &[&str], width: usize) -> String {
    if words.len() <= 1 {
        return words[0].to_string();
    }
    
    let word_chars: usize = words.iter().map(|w| w.chars().count()).sum();
    let total_spaces = width - word_chars;
    let gaps = words.len() - 1;
    let base_spaces = total_spaces / gaps;
    let extra_spaces = total_spaces % gaps;
    
    let mut result = String::new();
    for (i, word) in words.iter().enumerate() {
        if i > 0 {
            let spaces = base_spaces + if (i - 1) < extra_spaces { 1 } else { 0 };
            for _ in 0..spaces {
                result.push(' ');
            }
        }
        result.push_str(word);
    }
    
    result
}
```

Wait, I have duplicated code for the chunking. Let me refactor that into a helper function.

```rust
fn cut_word(word: &str, width: usize) -> Vec<String> {
    let chars: Vec<char> = word.chars().collect();
    chars.chunks(width).map(|c| c.iter().collect::<String>()).collect()
}
```

Then in wrap_paragraph:

```rust
None => {
    if word_chars > width {
        let chunks = cut_word(word, width);
        for (i, chunk) in chunks.iter().enumerate() {
            if i + 1 < chunks.len() {
                lines.push(chunk.clone());
            } else {
                current_line = Some(chunk.clone());
            }
        }
    } else {
        current_line = Some(word.clone());
    }
}
```

Hmm, but there's still duplication between the None and Some cases. Let me think about how to unify.

Actually, the logic is: when we need to start a new line (either because current_line is None, or because the word doesn't fit), we:
1. If current_line is Some, push it to lines.
2. Set current_line to None.
3. Process the word on the empty line.

Let me refactor:

```rust
fn wrap_paragraph(words: &[String], width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut current_line: Option<String> = None;
    
    for word in words {
        let word_chars = word.chars().count();
        
        // If current_line is not empty and word doesn't fit, push it and start fresh.
        if let Some(cur) = &current_line {
            if cur.chars().count() + 1 + word_chars > width {
                lines.push(cur.clone());
                current_line = None;
            }
        }
        
        // Now process the word (current_line is None).
        if word_chars > width {
            let chunks = cut_word(word, width);
            for (i, chunk) in chunks.iter().enumerate() {
                if i + 1 < chunks.len() {
                    lines.push(chunk.clone());
                } else {
                    current_line = Some(chunk.clone());
                }
            }
        } else {
            current_line = Some(word.clone());
        }
    }
    
    if let Some(cur) = current_line {
        lines.push(cur);
    }
    
    lines
}
```

Wait, there's a borrow issue. I'm borrowing current_line immutably in the `if let Some(cur) = &current_line`, then mutating it. Let me restructure to avoid the borrow.

```rust
for word in words {
    let word_chars = word.chars().count();
    
    // If current_line is not empty and word doesn't fit, push it and start fresh.
    if current_line.as_ref().map_or(false, |cur| cur.chars().count() + 1 + word_chars > width) {
        if let Some(cur) = current_line.take() {
            lines.push(cur);
        }
    }
    
    // Now process the word (current_line is None).
    if word_chars > width {
        let chunks = cut_word(word, width);
        for (i, chunk) in chunks.iter().enumerate() {
            if i + 1 < chunks.len() {
                lines.push(chunk.clone());
            } else {
                current_line = Some(chunk.clone());
            }
        }
    } else {
        current_line = Some(word.clone());
    }
}
```

This is cleaner. Let me trace through the example again.

width = 3, words = ["abcdef", "gh"].

- word = "abcdef", word_chars = 6. current_line = None. The condition `current_line.as_ref().map_or(...)` is false (None). So we skip. word_chars = 6 > 3. chunks = ["abc", "def"]. i=0: push "abc". i=1: current_line = "def".
  - lines = ["abc"], current_line = "def"
- word = "gh", word_chars = 2. current_line = Some("def"). Condition: "def".chars().count() + 1 + 2 = 6 > 3. True. So push "def", current_line = None. word_chars = 2 <= 3. current_line = "gh".
  - lines = ["abc", "def"], current_line = "gh"
- End. current_line = Some("gh"). lines.push("gh").
  - lines = ["abc", "def", "gh"]

Good.

Let me trace a simpler example. width = 4, words = ["hello", "world"].

- word = "hello", word_chars = 5. current_line = None. Condition false. word_chars = 5 > 4. chunks = ["hel", "lo"]. i=0: push "hel". i=1: current_line = "lo".
  - lines = ["hel"], current_line = "lo"
- word = "world", word_chars = 5. current_line = Some("lo"). Condition: "lo".chars().count() + 1 + 5 = 7 > 4. True. push "lo", current_line = None. word_chars = 5 > 4. chunks = ["wor", "ld"]. i=0: push "wor". i=1: current_line = "ld".
  - lines = ["hel", "lo", "wor"], current_line = "ld"
- End. current_line = Some("ld"). lines.push("ld").
  - lines = ["hel", "lo", "wor", "ld"]

Hmm, that seems right for greedy wrapping of a long word.

Let me trace width = 11, words = ["the", "quick", "brown", "fox"].

- word = "the", word_chars = 3. current_line = None. word_chars <= 11. current_line = "the".
  - current_line = "the"
- word = "quick", word_chars = 5. current_line = Some("the"). Condition: 3 + 1 + 5 = 9 <= 11. So current_line = "the quick".
  - current_line = "the quick"
- word = "brown", word_chars = 5. current_line = Some("the quick"). Condition: 9 + 1 + 5 = 15 > 11. True. push "the quick", current_line = None. word_chars = 5 <= 11. current_line = "brown".
  - lines = ["the quick"], current_line = "brown"
- word = "fox", word_chars = 3. current_line = Some("brown"). Condition: 5 + 1 + 3 = 9 <= 11. So current_line = "brown fox".
  - current_line = "brown fox"
- End. current_line = Some("brown fox"). lines.push("brown fox").
  - lines = ["the quick", "brown fox"]

Good.

Now let me think about justify. For the paragraph "the quick brown fox" with width 11:
- Line "the quick" (not last): justify. words = ["the", "quick"]. word_chars = 3 + 5 = 8. total_spaces = 11 - 8 = 3. gaps = 1. base_spaces = 3. extra_spaces = 0. So "the" + 3 spaces + "quick" = "the   quick". Length = 3 + 3 + 5 = 11. Good.
- Line "brown fox" (last): left as is. "brown fox".

Good.

Let me think about a multi-gap example. width = 17, words = ["cat", "dog", "fish", "bird"].

- word = "cat", word_chars = 3. current_line = "cat".
- word = "dog", word_chars = 3. current_line = Some("cat"). Condition: 3 + 1 + 3 = 7 <= 17. current_line = "cat dog".
- word = "fish", word_chars = 4. current_line = Some("cat dog"). Condition: 7 + 1 + 4 = 12 <= 17. current_line = "cat dog fish".
- word = "bird", word_chars = 4. current_line = Some("cat dog fish"). Condition: 12 + 1 + 4 = 17 <= 17. current_line = "cat dog fish bird".
- End. lines = ["cat dog fish bird"].

Justify: only one line, so it's the last line, left as is.

Hmm, let me make an example with multiple lines. width = 12, words = ["cat", "dog", "fish", "bird"].

- word = "cat", current_line = "cat".
- word = "dog", condition: 3 + 1 + 3 = 7 <= 12. current_line = "cat dog".
- word = "fish", condition: 7 + 1 + 4 = 12 <= 12. current_line = "cat dog fish".
- word = "bird", condition: 12 + 1 + 4 = 17 > 12. push "cat dog fish", current_line = None. current_line = "bird".
- End. lines = ["cat dog fish", "bird"].

Justify:
- Line "cat dog fish" (not last): words = ["cat", "dog", "fish"]. word_chars = 3 + 3 + 4 = 10. total_spaces = 12 - 10 = 2. gaps = 2. base_spaces = 1. extra_spaces = 0. So "cat" + 1 space + "dog" + 1 space + "fish" = "cat dog fish". Length = 12. Good.
- Line "bird" (last): left as is.

Hmm, no visible difference. Let me make total_spaces not divisible. width = 13, words = ["cat", "dog", "fish"].

- word = "cat", current_line = "cat".
- word = "dog", condition: 7 <= 13. current_line = "cat dog".
- word = "fish", condition: 7 + 1 + 4 = 12 <= 13. current_line = "cat dog fish".
- End. lines = ["cat dog fish"].

Only one line. Let me add more. width = 13, words = ["cat", "dog", "fish", "bird"].

- word = "cat", current_line = "cat".
- word = "dog", condition: 7 <= 13. current_line = "cat dog".
- word = "fish", condition: 12 <= 13. current_line = "cat dog fish".
- word = "bird", condition: 12 + 1 + 4 = 17 > 13. push "cat dog fish", current_line = "bird".
- End. lines = ["cat dog fish", "bird"].

Justify:
- Line "cat dog fish" (not last): word_chars = 10. total_spaces = 13 - 10 = 3. gaps = 2. base_spaces = 1, extra_spaces = 1. So gap 0 gets 2 spaces, gap 1 gets 1 space. "cat  dog fish". Length = 3 + 2 + 3 + 1 + 4 = 13. Good.

Great, the wider gap comes first.

Now let me reconsider the paragraph splitting edge cases.

What if text is empty? Then text.lines() yields nothing. paragraphs is empty. result is empty. Good.

What if text is all whitespace? Like "  \n\n  ". text.lines() yields ["  ", "", "  "]. All are blank. paragraphs is empty. result is empty. Good.

What about a single word? width = 5, text = "hello". 
- split_paragraphs: lines = ["hello"]. current = ["hello"]. paragraphs = [["hello"]].
- words = ["hello"]. wrap_paragraph: current_line = "hello". lines = ["hello"].
- result = ["hello"].

Good.

Now, let me reconsider the panic. The task says "Both functions panic if `width` is 0." I use `assert!(width != 0, ...)`. That should panic. But let me make sure the panic message is reasonable. Actually, the exact message probably doesn't matter for tests, but let me keep it informative.

Hmm, actually, let me reconsider. If width is 0, then cut_word would panic because chunks(0) panics. So even without the assert, it would panic. But the assert makes it explicit and gives a clearer message. Let me keep the assert.

Actually, wait. Let me reconsider whether `chunks(0)` panics. Yes, `slice::chunks` panics if `chunk_size` is 0. So cut_word would panic. But the assert is cleaner.

Let me also double check: in justify_line, if width is 0, then... but we already assert width != 0 before calling. So it's fine.

Now let me reconsider the word splitting. I'm using `l.split_whitespace()` for each line and collecting into words. Then in wrap_paragraph, I use these words. In justify_line, I split the line by whitespace again.

Wait, there might be a subtle issue. In justify_line, I split the line by whitespace to get words. But the line was created by wrap_paragraph, which joins words with single spaces. So split_whitespace gives back the same words. Good.

But actually, I realize I could just pass the words to justify_line directly. But the issue is that a line might contain a cut word (single word) or multiple words. Let me just split the line by whitespace, which is clean.

Actually, let me reconsider. There's a potential issue: what if a word contains non-breaking spaces or other Unicode whitespace?

Time is up. Stop thinking and write the final answer now.