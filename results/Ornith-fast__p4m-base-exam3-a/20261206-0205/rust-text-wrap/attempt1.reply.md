Looking at this task, I need to implement text wrapping and justification, counting characters (not bytes), with careful handling of paragraphs, greedy line filling, long-word cutting, and space distribution.

Let me trace through the key algorithms:
- **Paragraphs**: split on blank lines (empty/whitespace-only), join results with `""`
- **Wrap**: greedily fill lines; words longer than `width` get cut into `width`-char pieces
- **Justify**: distribute extra spaces across gaps, wider gaps first, except last line of each paragraph and single-word lines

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
    let mut current: Option<String> = None;

    for &word in words {
        let word_len = word.chars().count();

        if word_len > width {
            // A long word starts a new line unless the current line is empty.
            if current.is_some() {
                lines.push(current.take().unwrap());
                current = None;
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
                    current = Some(piece);
                }
                idx += width;
            }
        } else {
            match &current {
                None => {
                    current = Some(word.to_string());
                }
                Some(cur) => {
                    let new_len = cur.chars().count() + 1 + word_len;
                    if new_len <= width {
                        cur.push(' ');
                        cur.push_str(word);
                    } else {
                        lines.push(current.take().unwrap());
                        current = Some(word.to_string());
                    }
                }
            }
        }
    }

    if let Some(cur) = current {
        lines.push(cur);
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