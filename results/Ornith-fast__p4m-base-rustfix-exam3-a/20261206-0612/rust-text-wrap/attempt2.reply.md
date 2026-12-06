The bug is in `fill_paragraph`: I computed `cur_len` as the sum of word lengths only, ignoring the spaces between words. So `cur_len + 1 + wlen` undercounted the actual rendered length. I need to track the actual rendered length (including existing spaces).

For example, with `["a", "b"]`, the sum of word lengths is `2`, but the rendered length is `3` (`a b`). My check `2 + 1 + 1 = 4 <= 4` incorrectly accepted `c`, producing `a b c`; the correct check uses rendered length `3 + 1 + 1 = 5 > 4`, correctly starting a new line.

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
    // Rendered length of `current` including the spaces between words.
    let mut current_len: usize = 0;

    for word in words {
        let wlen = word.chars().count();

        if wlen > width {
            // A long word starts a new line unless the current line is empty.
            if !current.is_empty() {
                lines.push(std::mem::take(&mut current));
                current_len = 0;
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
                    current_len += chunk.len();
                }
            }
        } else if current.is_empty() {
            current.push(word.clone());
            current_len = wlen;
        } else if current_len + 1 + wlen <= width {
            // current_len already counts the spaces between existing words,
            // so this correctly accounts for the one space before the word.
            current.push(word.clone());
            current_len += 1 + wlen;
        } else {
            lines.push(std::mem::take(&mut current));
            current_len = 0;
            current.push(word.clone());
            current_len = wlen;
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
            // Gap before word `i` is gap index `i - 1`; the first `extra`
            // gaps are one space wider.
            let spaces = base + if i <= extra { 1 } else { 0 };
            for _ in 0..spaces {
                result.push(' ');
            }
        }
        result.push_str(word);
    }

    result
}
```