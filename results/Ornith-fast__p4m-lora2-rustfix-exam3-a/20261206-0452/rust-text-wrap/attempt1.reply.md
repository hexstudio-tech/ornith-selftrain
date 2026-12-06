Looking at this task, I need to implement text wrapping and justification, counting characters (not bytes), with paragraph separation via blank lines.

Let me trace through the key rules:
- **Wrap**: greedy line filling, long words cut into `width`-sized pieces, paragraphs separated by single empty strings
- **Justify**: same lines, but every line except the last of each paragraph is padded to exactly `width` with uneven gaps (wider first)

Here's my implementation:

src/lib.rs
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
                let line_words: Vec<String> = line.split_whitespace().map(|s| s.to_string()).collect();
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