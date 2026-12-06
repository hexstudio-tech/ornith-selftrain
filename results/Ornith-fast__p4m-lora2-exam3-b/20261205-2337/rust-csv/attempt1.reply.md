Looking at this task, I need to implement a CSV parser and writer following the detailed spec.

Let me analyze the key requirements:
- Record/field parsing with proper quote handling
- Line counting (every `\n` counts, even inside quotes)
- Three error types with specific line reporting
- Round-trip writing

Here's my implementation:

src/lib.rs
```rust
use std::error::Error;
use std::fmt;

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum CsvError {
    UnclosedQuote { line: usize },
    BadQuote { line: usize },
    FieldCount { line: usize, expected: usize, found: usize },
}

impl fmt::Display for CsvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CsvError::UnclosedQuote { line } => write!(f, "line {line}: unclosed quote"),
            CsvError::BadQuote { line } => write!(f, "line {line}: bad quote"),
            CsvError::FieldCount { line, expected, found } => {
                write!(f, "line {line}: expected {expected} fields, found {found}")
            }
        }
    }
}

impl Error for CsvError {}

fn parse_field(
    chars: &[char],
    pos: usize,
    line: usize,
) -> Result<(String, usize, usize), CsvError> {
    if pos >= chars.len() {
        return Ok(("".to_string(), pos, line));
    }

    if chars[pos] == '"' {
        let quote_start_line = line;
        let mut value = String::new();
        let mut p = pos + 1;
        loop {
            if p >= chars.len() {
                return Err(CsvError::UnclosedQuote { line: quote_start_line });
            }
            match chars[p] {
                '"' => {
                    if p + 1 < chars.len() && chars[p + 1] == '"' {
                        value.push('"');
                        p += 2;
                    } else {
                        p += 1;
                        if p < chars.len() {
                            match chars[p] {
                                ',' | '\n' => {}
                                '\r' => {
                                    if !(p + 1 < chars.len() && chars[p + 1] == '\n') {
                                        return Err(CsvError::BadQuote { line });
                                    }
                                }
                                _ => return Err(CsvError::BadQuote { line }),
                            }
                        }
                        return Ok((value, p, line));
                    }
                }
                '\n' => {
                    value.push('\n');
                    line += 1;
                    p += 1;
                }
                _ => {
                    value.push(chars[p]);
                    p += 1;
                }
            }
        }
    } else {
        let mut value = String::new();
        let mut p = pos;
        loop {
            if p >= chars.len() {
                break;
            }
            match chars[p] {
                ',' | '\n' => break,
                '\r' => {
                    if p + 1 < chars.len() && chars[p + 1] == '\n' {
                        break;
                    }
                    value.push('\r');
                    p += 1;
                }
                '"' => return Err(CsvError::BadQuote { line }),
                _ => {
                    value.push(chars[p]);
                    p += 1;
                }
            }
        }
        Ok((value, p, line))
    }
}

pub fn parse(text: &str) -> Result<Vec<Vec<String>>, CsvError> {
    let chars: Vec<char> = text.chars().collect();
    let n = chars.len();
    let mut pos = 0usize;
    let mut line = 1usize;
    let mut records: Vec<Vec<String>> = Vec::new();
    let mut expected_fields: Option<usize> = None;

    while pos < n {
        let record_start_line = line;
        let mut record: Vec<String> = Vec::new();

        loop {
            let (field, new_pos, new_line) = parse_field(&chars, pos, line)?;
            record.push(field);
            pos = new_pos;
            line = new_line;

            if pos >= n {
                break;
            }
            match chars[pos] {
                ',' => {
                    pos += 1;
                }
                '\n' => {
                    line += 1;
                    pos += 1;
                    break;
                }
                '\r' => {
                    if pos + 1 < n && chars[pos + 1] == '\n' {
                        line += 1;
                        pos += 2;
                    } else {
                        pos += 1;
                    }
                    break;
                }
                _ => break,
            }
        }

        match expected_fields {
            None => expected_fields = Some(record.len()),
            Some(expected) => {
                if record.len() != expected {
                    return Err(CsvError::FieldCount {
                        line: record_start_line,
                        expected,
                        found: record.len(),
                    });
                }
            }
        }

        records.push(record);
    }

    Ok(records)
}

fn needs_quoting(s: &str) -> bool {
    s.contains(',') || s.contains('"') || s.contains('\r') || s.contains('\n')
}

pub fn write(records: &[Vec<String>]) -> String {
    let mut out = String::new();
    for record in records {
        let mut first = true;
        for field in record {
            if !first {
                out.push(',');
            }
            first = false;
            if needs_quoting(field) {
                out.push('"');
                for c in field.chars() {
                    if c == '"' {
                        out.push_str("\"\"");
                    } else {
                        out.push(c);
                    }
                }
                out.push('"');
            } else {
                out.push_str(field);
            }
        }
        out.push('\n');
    }
    out
}
```

Let me verify the key behaviors with a trace:

- **Empty text** `""`: `pos < n` is false immediately → `Ok([])`. ✓
- **Final newline** `"a\n"`: parses `["a"]`, then `pos=2 ≥ n=2` exits → no trailing empty record. ✓
- **Empty line** `"\n"`: parses one empty field `[""]`, then exits → `[[""]]`. ✓
- **Quoted with newline** `"a\nb"`: the `\n` increments `line` inside the field, value preserves it. ✓
- **Unclosed quote** `"abc`: reaches end inside quotes → `UnclosedQuote { line: 1 }`. ✓
- **Bad quote** `a"b`: unquoted field hits `"` → `BadQuote`. ✓
- **Bad quote after close** `"a"b`: char after closing `"` isn't `,`/`\n`/`\r\n` → `BadQuote`. ✓
- **Field count** mismatch → `FieldCount` at record start line. ✓
- **Round-trip**: `write` quotes only when needed and doubles `"`, so `parse(write(x)) == x`. ✓