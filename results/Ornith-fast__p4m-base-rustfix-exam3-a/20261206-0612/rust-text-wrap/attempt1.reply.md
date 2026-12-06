Looking at this task, I need to implement greedy text wrapping with paragraph handling and word justification.

Let me analyze the requirements:
- **Wrap**: split into paragraphs (blank-line separated), fill lines greedily, cut overlong words into `width`-length pieces
- **Justify**: same lines, but justify all but the last line of each paragraph

Key subtlety: lengths are in `char`s (not bytes), so I must count characters. I'll track words per line as owned `String`s to handle cut pieces cleanly.

Let me verify my algorithm against the examples, then write it.

src/lib.rs
```rust
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0, "width must be non-zero");

    let paragraphs = split_paragraphs(text);

    let mut result: Vec<String> = Vec::new();
    for (i, para) in paragraphs.iter().enumerate() {
        if i > 0 {
            result.push(String::new());
        }
        let lines = fill_paragraph(para, width);
        for line in lines {
            result.push(line.join(" "));
        }
    }

    result
}

pub fn justify(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0, "width must be non-zero");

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
                result.push(justify_line(line, width));
            } else {
                result.push(line.join(" "));
            }
        }
    }

    result
}

/// Split the text into paragraphs separated by one or more blank lines
/// (lines that are empty or contain only whitespace). Returns each
/// paragraph as a list of its words.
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

/// Fill a single paragraph's words into lines greedily, returning the
/// words on each line. Overlong words are cut into `width`-character
/// pieces; each piece (except the last) occupies its own line, and the
/// last piece becomes the start of the next line.
fn fill_paragraph(words: &[String], width: usize) -> Vec<Vec<String>> {
    let mut lines: Vec<Vec<String>> = Vec::new();
    let mut current: Vec<String> = Vec::new();

    for word in words {
        let wlen = word.chars().count();

        if wlen > width {
            // A long word starts a new line unless the current line is empty.
            if !current.is_empty() {
                lines.push(std::mem::take(&mut current));
            }
            // Cut the word into pieces of `width` characters.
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

/// Widen a line to exactly `width` characters by distributing spaces
/// between its words. The wider gaps come first; gaps differ by at most
/// one space. A line with a single word is returned unchanged.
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