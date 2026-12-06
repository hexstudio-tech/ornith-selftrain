The failure shows the justification spacing is off. The expected `"aa  b c"` has 3 spaces total (2 between "aa" and "b", 1 between "b" and "c"), but my code produced `"aa b c"` with only 1 space per gap.

The bug is in the remainder distribution condition. In my word-indexed loop (where `i` is the index of the word *after* a gap), the gap before word `i` is gap index `i-1` in 0-based terms. The first `remainder` gaps should get an extra space, so the condition should be `i <= remainder`, not `i < remainder`.

Let me verify: with width=7, words "aa"(2), "b"(1), "c"(1): `extra = 7 - 4 - 2 = 1`, `base = 0`, `remainder = 1`. 
- `i=1` (word "b"): `1 <= 1` → extra space → 2 spaces total ✓
- `i=2` (word "c"): `2 <= 1` false → 1 space total ✓

Result: `"aa  b c"` ✓

src/lib.rs
```rust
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

fn wrap_paragraph(words: Vec<&str>, width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut current: String = String::new();

    for word in words {
        let word_len = word.chars().count();

        if word_len > width {
            // Word longer than width: start a new line if current is not empty.
            if !current.is_empty() {
                lines.push(std::mem::take(&mut current));
            }
            // Cut into pieces of `width`; the last piece is a normal line.
            let chars: Vec<char> = word.chars().collect();
            let chunks: Vec<&[char]> = chars.chunks(width).collect();
            for (i, chunk) in chunks.iter().enumerate() {
                if i + 1 < chunks.len() {
                    let s: String = chunk.iter().collect();
                    lines.push(s);
                } else {
                    let s: String = chunk.iter().collect();
                    current = s;
                }
            }
        } else if current.is_empty() {
            current.push_str(word);
        } else if current.chars().count() + 1 + word_len <= width {
            current.push(' ');
            current.push_str(word);
        } else {
            lines.push(std::mem::take(&mut current));
            current.push_str(word);
        }
    }

    if !current.is_empty() {
        lines.push(current);
    }

    lines
}

fn justify_line(line: &str, width: usize) -> String {
    let words: Vec<&str> = line.split_whitespace().collect();
    if words.len() <= 1 {
        return line.to_string();
    }

    let n = words.len();
    let gaps = n - 1;
    let word_len_sum: usize = words.iter().map(|w| w.chars().count()).sum();
    let extra = width - word_len_sum - gaps;
    let base = extra / gaps;
    let remainder = extra % gaps;

    let mut result = String::new();
    for (i, word) in words.iter().enumerate() {
        if i > 0 {
            let spaces = base + 1 + if i <= remainder { 1 } else { 0 };
            for _ in 0..spaces {
                result.push(' ');
            }
        }
        result.push_str(word);
    }
    result
}

pub fn wrap(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0, "width must be non-zero");
    let paragraphs = split_paragraphs(text);
    let mut result: Vec<String> = Vec::new();
    for (i, paragraph) in paragraphs.iter().enumerate() {
        let words: Vec<&str> =
            paragraph.iter().flat_map(|l| l.split_whitespace()).collect();
        let lines = wrap_paragraph(words, width);
        if i > 0 {
            result.push(String::new());
        }
        result.extend(lines);
    }
    result
}

pub fn justify(text: &str, width: usize) -> Vec<String> {
    assert!(width != 0, "width must be non-zero");
    let paragraphs = split_paragraphs(text);
    let mut result: Vec<String> = Vec::new();
    for (i, paragraph) in paragraphs.iter().enumerate() {
        let words: Vec<&str> =
            paragraph.iter().flat_map(|l| l.split_whitespace()).collect();
        let lines = wrap_paragraph(words, width);
        if i > 0 {
            result.push(String::new());
        }
        let last_idx = lines.len().saturating_sub(1);
        for (j, line) in lines.iter().enumerate() {
            if j < last_idx {
                result.push(justify_line(line, width));
            } else {
                result.push(line.clone());
            }
        }
    }
    result
}
```