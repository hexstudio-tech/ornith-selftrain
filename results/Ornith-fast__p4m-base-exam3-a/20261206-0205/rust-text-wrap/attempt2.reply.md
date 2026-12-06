The error is because `cur` is a `&String` (from matching on `&current`), so it can't be mutated. I'll rewrite `wrap_paragraph` to use a `String` directly with a boolean flag instead of `Option<String>`.

```rust
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0, "width must be greater than 0");

    let paragraphs = get_paragraphs(text);
    let mut result: Vec<String> = Vec::new();

    for (i, paragraph) in paragraphs.iter().enumerate() {
        if i > 0 {
            result.push(String::new());
        }
        let words: Vec<&str> = paragraph
            .iter()
            .flat_map(|line| line.split_whitespace())
            .collect();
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
        let words: Vec<&str> = paragraph
            .iter()
            .flat_map(|line| line.split_whitespace())
            .collect();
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
    let mut current = String::new();
    let mut has_current = false;

    for &word in words {
        let word_len = word.chars().count();

        if word_len > width {
            // A long word starts a new line unless the current line is empty.
            if has_current {
                lines.push(std::mem::take(&mut current));
                has_current = false;
            }

            // Cut the word into pieces of `width` characters.
            let chars: Vec<char> = word.chars().collect();
            let mut idx = 0;
            while idx < chars.len() {
                let piece_len = width.min(chars.len() - idx);
                let piece: String = chars[idx..idx + piece_len].iter().collect();
                if idx + piece_len < chars.len() {
                    lines.push(piece);
                } else {
                    // The last piece becomes the current line to continue from.
                    current = piece;
                    has_current = true;
                }
                idx += width;
            }
        } else {
            if !has_current {
                current.push_str(word);
                has_current = true;
            } else {
                let new_len = current.chars().count() + 1 + word_len;
                if new_len <= width {
                    current.push(' ');
                    current.push_str(word);
                } else {
                    lines.push(std::mem::take(&mut current));
                    has_current = false;
                    current.push_str(word);
                    has_current = true;
                }
            }
        }
    }

    if has_current {
        lines.push(current);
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

    let mut result = String::new();
    for (i, word) in words.iter().enumerate() {
        if i > 0 {
            // The first `remainder` gaps get one extra space (wider gaps first).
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