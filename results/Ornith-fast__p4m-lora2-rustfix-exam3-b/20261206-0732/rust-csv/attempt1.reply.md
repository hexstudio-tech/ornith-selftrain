Looking at this task, I need to implement a CSV parser and writer with careful handling of quoted fields, line endings, and error tracking.

Let me analyze the key requirements:
- Records end with `\n` or `\r\n`; lone `\r` is ordinary
- Quoted fields handle `""` escapes, embedded commas/line breaks
- Three error types with specific line numbers
- `Display` implementation for the error format
- `write` must round-trip with `parse`

Let me write the implementation:

src/lib.rs
```rust
use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CsvError {
    UnclosedQuote { line: usize },
    BadQuote { line: usize },
    FieldCount { line: usize, expected: usize, found: usize },
}

impl fmt::Display for CsvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CsvError::UnclosedQuote { line } => write!(f, "line {}: unclosed quote", line),
            CsvError::BadQuote { line } => write!(f, "line {}: bad quote", line),
            CsvError::FieldCount { line, expected, found } => {
                write!(f, "line {}: expected {} fields, found {}", line, expected, found)
            }
        }
    }
}

impl Error for CsvError {}

pub fn parse(text: &str) -> Result<Vec<Vec<String>>, CsvError> {
    let chars: Vec<char> = text.chars().collect();
    let n = chars.len();
    let mut i = 0usize;
    let mut line = 1usize;
    let mut records: Vec<Vec<String>> = Vec::new();
    let mut expected: Option<usize> = None;

    while i < n {
        let record_start_line = line;
        let mut record: Vec<String> = Vec::new();

        loop {
            let field = read_field(&chars, &mut i, &mut line)?;
            record.push(field);

            if i >= n {
                break;
            }
            if chars[i] == ',' {
                i += 1;
                continue;
            }
            if chars[i] == '\n' {
                line += 1;
                i += 1;
                break;
            }
            if chars[i] == '\r' && i + 1 < n && chars[i + 1] == '\n' {
                line += 1;
                i += 2;
                break;
            }
            // For quoted fields this is caught inside read_field;
            // reaching here for an unquoted field shouldn't happen.
            break;
        }

        match expected {
            None => expected = Some(record.len()),
            Some(exp) => {
                if record.len() != exp {
                    return Err(CsvError::FieldCount {
                        line: record_start_line,
                        expected: exp,
                        found: record.len(),
                    });
                }
            }
        }

        records.push(record);
    }

    Ok(records)
}

fn read_field(
    chars: &[char],
    i: &mut usize,
    line: &mut usize,
) -> Result<String, CsvError> {
    if chars[*i] == '"' {
        let start_line = *line;
        *i += 1;
        let mut value = String::new();
        loop {
            if *i >= chars.len() {
                return Err(CsvError::UnclosedQuote { line: start_line });
            }
            if chars[*i] == '"' {
                if *i + 1 < chars.len() && chars[*i + 1] == '"' {
                    value.push('"');
                    *i += 2;
                } else {
                    *i += 1;
                    break;
                }
            } else if chars[*i] == '\n' {
                *line += 1;
                value.push('\n');
                *i += 1;
            } else if chars[*i] == '\r' {
                if *i + 1 < chars.len() && chars[*i + 1] == '\n' {
                    *line += 1;
                    value.push('\r');
                    value.push('\n');
                    *i += 2;
                } else {
                    value.push('\r');
                    *i += 1;
                }
            } else {
                value.push(chars[*i]);
                *i += 1;
            }
        }

        if *i < chars.len()
            && chars[*i] != ','
            && chars[*i] != '\n'
            && !(chars[*i] == '\r' && *i + 1 < chars.len() && chars[*i + 1] == '\n')
        {
            return Err(CsvError::BadQuote { line: *line });
        }
        Ok(value)
    } else {
        let mut value = String::new();
        loop {
            if *i >= chars.len() {
                break;
            }
            let c = chars[*i];
            if c == ',' {
                break;
            }
            if c == '\n' {
                break;
            }
            if c == '\r' && *i + 1 < chars.len() && chars[*i + 1] == '\n' {
                break;
            }
            if c == '"' {
                return Err(CsvError::BadQuote { line: *line });
            }
            value.push(c);
            *i += 1;
        }
        Ok(value)
    }
}

pub fn write(records: &[Vec<String>]) -> String {
    let mut out = String::new();
    for record in records {
        for (idx, field) in record.iter().enumerate() {
            if idx > 0 {
                out.push(',');
            }
            if needs_quoting(field) {
                out.push('"');
                for c in field.chars() {
                    if c == '"' {
                        out.push('"');
                        out.push('"');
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

fn needs_quoting(s: &str) -> bool {
    s.contains(',') || s.contains('"') || s.contains('\r') || s.contains('\n')
}
```

Key design decisions:

1. **Line counting**: A single `line` counter starts at 1 and increments on every `\n` consumed—both inside quoted fields and as record terminators (`\n` or the `\n` of `\r\n`).

2. **`\r\n` handling**: Unquoted fields break at `\r\n` (treating it as a line break terminator, not consuming the `\r`), while quoted fields consume `\r\n` as part of the value. A lone `\r` is always treated as an ordinary character.

3. **Error precedence**: Records are processed left-to-right, fields within each record left-to-right, so the first error encountered is naturally the first in the text.

4. **`FieldCount`**: The first record's field count establishes the expected count; later mismatches report the record's starting line.

5. **`write`**: Quotes only when the field contains `,`, `"`, `\r`, or `\n`, doubling embedded quotes—guaranteeing round-trip fidelity with `parse`.