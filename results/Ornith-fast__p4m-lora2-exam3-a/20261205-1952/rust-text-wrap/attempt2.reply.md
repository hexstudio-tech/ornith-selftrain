The lifetime error comes from the closure `flush` having mismatched lifetimes for its input and output references. Let me rewrite the code to avoid this by inlining the flush logic.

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

    for line in text.lines() {
        if line.trim().is_empty() {
            if !current_paragraph.is_empty() {
                let paragraph = std::mem::take(&mut current_paragraph);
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
    if !current_paragraph.is_empty() {
        let paragraph = std::mem::take(&mut current_paragraph);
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

The fix removes the closure that had the lifetime mismatch. Instead, the flush logic is inlined in two places (once inside the loop when encountering a blank line, and once at the end). Using `std::mem::take(&mut current_paragraph)` clears the vector and returns the collected words with the correct lifetime, avoiding the `'1` must outlive `'2` error.