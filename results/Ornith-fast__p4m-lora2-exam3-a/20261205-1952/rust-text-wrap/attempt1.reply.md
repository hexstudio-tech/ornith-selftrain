Looking at this task, I need to implement text wrapping and justification, counting characters (not bytes).

Let me analyze the requirements:
- **Wrap**: Split into paragraphs (separated by blank lines), greedily fill lines, cut long words into `width`-length pieces.
- **Justify**: Same lines, but pad non-final lines of each paragraph to exactly `width` with distributed spaces.

Let me write the implementation:

src/lib.rs
```rust
fn wrap_words(words: &[&str], width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut current: Option<String> = None;

    for word in words {
        let wlen = word.chars().count();

        if wlen > width {
            // A word longer than width starts on its own line(s).
            if let Some(cur) = current.take() {
                lines.push(cur);
            }
            let chars: Vec<char> = word.chars().collect();
            let pieces: Vec<String> = chars
                .chunks(width)
                .map(|c| c.iter().collect::<String>())
                .collect();
            // Every piece except the last goes on its own line.
            for piece in &pieces[..pieces.len() - 1] {
                lines.push(piece.clone());
            }
            // The last piece is a normal line that the next words can continue.
            current = Some(pieces[pieces.len() - 1].clone());
        } else {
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
            let spaces = base + if (i - 1) < extra { 1 } else { 0 };
            for _ in 0..spaces {
                result.push(' ');
            }
        }
        result.push_str(word);
    }
    result
}

fn justify_paragraph(paragraph: &[String], width: usize, result: &mut Vec<String>) {
    let n = paragraph.len();
    for (i, line) in paragraph.iter().enumerate() {
        if i < n - 1 {
            // Not the last line of the paragraph: justify it.
            let words: Vec<&str> = line.split_whitespace().collect();
            if words.len() > 1 {
                result.push(justify_line(line, width));
            } else {
                result.push(line.clone());
            }
        } else {
            // Last line of the paragraph: leave as is.
            result.push(line.clone());
        }
    }
}

pub fn wrap(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0, "width must be non-zero");

    let mut result: Vec<String> = Vec::new();
    let mut current_paragraph: Vec<&str> = Vec::new();

    let flush = |paragraph: &mut Vec<&str>| -> Option<Vec<&str>> {
        if paragraph.is_empty() {
            None
        } else {
            Some(std::mem::take(paragraph))
        }
    };

    for line in text.lines() {
        if line.trim().is_empty() {
            if let Some(paragraph) = flush(&mut current_paragraph) {
                let words: Vec<&str> =
                    paragraph.iter().flat_map(|l| l.split_whitespace()).collect();
                let wrapped = wrap_words(&words, width);
                if !result.is_empty() {
                    result.push(String::new());
                }
                result.extend(wrapped);
            }
        } else {
            current_paragraph.push(line);
        }
    }
    if let Some(paragraph) = flush(&mut current_paragraph) {
        let words: Vec<&str> =
            paragraph.iter().flat_map(|l| l.split_whitespace()).collect();
        let wrapped = wrap_words(&words, width);
        if !result.is_empty() {
            result.push(String::new());
        }
        result.extend(wrapped);
    }

    result
}

pub fn justify(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0, "width must be non-zero");

    let wrapped = wrap(text, width);

    let mut result: Vec<String> = Vec::new();
    let mut para_start = 0usize;
    for (i, line) in wrapped.iter().enumerate() {
        if line.is_empty() {
            justify_paragraph(&wrapped[para_start..i], width, &mut result);
            result.push(String::new());
            para_start = i + 1;
        }
    }
    justify_paragraph(&wrapped[para_start..], width, &mut result);

    result
}
```

**Explanation of the implementation:**

- **`wrap`**: Splits text into paragraphs using `lines()`, treating any line that is empty or whitespace-only as a separator. Within each paragraph, `split_whitespace()` extracts all words. Before extending the result with a paragraph's lines, an empty string is pushed as a separator (except for the first paragraph), guaranteeing exactly one separator between paragraphs and none at the ends.

- **`wrap_words`**: Greedily fills lines. A word fits if `current_len + 1 + word_len <= width`. Words longer than `width` are cut into `width`-length character chunks; all but the last chunk go on their own lines, and the last chunk becomes the continuing line.

- **`justify`**: Reuses `wrap`'s output, which already groups paragraphs separated by empty strings. It justifies every line except the last of each paragraph (single-word lines are left untouched). Spaces are distributed so gaps differ by at most one, with the wider gaps first (`base` spaces in every gap, `extra` gaps get one more).