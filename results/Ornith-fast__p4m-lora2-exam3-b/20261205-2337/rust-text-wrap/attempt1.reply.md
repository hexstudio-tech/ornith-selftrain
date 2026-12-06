Looking at this task, I need to implement text wrapping and justification, counting characters (not bytes).

Let me analyze the requirements:
- **Wrap**: split into paragraphs (separated by blank lines), greedily fill lines, cut long words into `width`-length pieces
- **Justify**: same lines, but expand non-final lines of each paragraph to exactly `width` with evenly-distributed spaces (wider gaps first)

Here's my implementation:

src/lib.rs
```rust
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0, "wrap {text:?} at {width}");

    let mut result: Vec<String> = Vec::new();

    for (pi, paragraph) in split_paragraphs(text).iter().enumerate() {
        if pi > 0 {
            result.push(String::new());
        }

        let words: Vec<String> = paragraph
            .iter()
            .flat_map(|l| l.split_whitespace())
            .map(|s| s.to_string())
            .collect();

        result.extend(wrap_paragraph(&words, width));
    }

    result
}

pub fn justify(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0, "justify {text:?} at {width}");

    let mut result: Vec<String> = Vec::new();

    for (pi, paragraph) in split_paragraphs(text).iter().enumerate() {
        if pi > 0 {
            result.push(String::new());
        }

        let words: Vec<String> = paragraph
            .iter()
            .flat_map(|l| l.split_whitespace())
            .map(|s| s.to_string())
            .collect();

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

/// Split text into paragraphs, where paragraphs are separated by one or more
/// blank lines (empty or whitespace-only lines).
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

/// Greedily wrap a list of words into lines of at most `width` characters.
fn wrap_paragraph(words: &[String], width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut current_line: Option<String> = None;

    for word in words {
        let word_chars = word.chars().count();

        // If the current line isn't empty and the word wouldn't fit, flush it.
        if current_line
            .as_ref()
            .map_or(false, |cur| cur.chars().count() + 1 + word_chars > width)
        {
            if let Some(cur) = current_line.take() {
                lines.push(cur);
            }
        }

        // Now place the word (current_line is None).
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

/// Cut a word into pieces of at most `width` characters each.
fn cut_word(word: &str, width: usize) -> Vec<String> {
    let chars: Vec<char> = word.chars().collect();
    chars
        .chunks(width)
        .map(|c| c.iter().collect::<String>())
        .collect()
}

/// Justify a line's words to exactly `width` characters, distributing spaces
/// as evenly as possible with wider gaps first. A single word is returned as-is.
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