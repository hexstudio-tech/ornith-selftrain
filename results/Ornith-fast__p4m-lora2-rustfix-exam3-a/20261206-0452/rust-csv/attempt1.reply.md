Looking at this task, I need to implement a CSV parser and writer with specific quoting rules, error handling, and line counting.

Let me analyze the key requirements:
- Record/field parsing with quoted fields (`` "" `` escapes, embedded commas/newlines)
- Three error types with specific line counting
- `Display`/`Error` impls with exact message formats
- `write` with minimal quoting

Here's my implementation:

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
    let bytes = text.as_bytes();
    let n = bytes.len();
    if n == 0 {
        return Ok(Vec::new());
    }

    let mut records: Vec<Vec<String>> = Vec::new();
    let mut i = 0usize;
    let mut line: usize = 1;
    let mut expected_count: Option<usize> = None;

    loop {
        if i >= n {
            break;
        }
        let record_start_line = line;
        let mut record: Vec<String> = Vec::new();

        loop {
            let value = parse_field(bytes, &mut i, &mut line)?;
            record.push(value);

            if i >= n {
                break;
            }
            match bytes[i] {
                b',' => {
                    i += 1;
                    continue;
                }
                b'\n' => {
                    line += 1;
                    i += 1;
                    break;
                }
                b'\r' => {
                    if i + 1 < n && bytes[i + 1] == b'\n' {
                        line += 1;
                        i += 2;
                        break;
                    }
                    return Err(CsvError::BadQuote { line });
                }
                _ => return Err(CsvError::BadQuote { line }),
            }
        }

        match expected_count {
            None => expected_count = Some(record.len()),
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

        if i >= n {
            break;
        }
    }

    Ok(records)
}

fn parse_field(
    bytes: &[u8],
    i: &mut usize,
    line: &mut usize,
) -> Result<String, CsvError> {
    let n = bytes.len();
    if *i >= n {
        return Ok(String::new());
    }

    if bytes[*i] == b'"' {
        let field_start_line = *line;
        *i += 1;
        let mut value: Vec<u8> = Vec::new();
        loop {
            if *i >= n {
                return Err(CsvError::UnclosedQuote { line: field_start_line });
            }
            if bytes[*i] == b'"' {
                if *i + 1 < n && bytes[*i + 1] == b'"' {
                    value.push(b'"');
                    *i += 2;
                } else {
                    *i += 1;
                    break;
                }
            } else if bytes[*i] == b'\n' {
                *line += 1;
                value.push(b'\n');
                *i += 1;
            } else {
                value.push(bytes[*i]);
                *i += 1;
            }
        }
        if *i < n && bytes[*i] != b',' && bytes[*i] != b'\n' && bytes[*i] != b'\r' {
            return Err(CsvError::BadQuote { line: *line });
        }
        return Ok(String::from_utf8(value).unwrap());
    }

    let mut value: Vec<u8> = Vec::new();
    loop {
        if *i >= n {
            break;
        }
        match bytes[*i] {
            b',' | b'\n' => break,
            b'\r' => {
                if *i + 1 < n && bytes[*i + 1] == b'\n' {
                    break;
                }
                value.push(b'\r');
                *i += 1;
            }
            b'"' => return Err(CsvError::BadQuote { line: *line }),
            other => {
                value.push(other);
                *i += 1;
            }
        }
    }
    Ok(String::from_utf8(value).unwrap())
}

pub fn write(records: &[Vec<String>]) -> String {
    let mut result = String::new();
    for record in records {
        for (idx, field) in record.iter().enumerate() {
            if idx > 0 {
                result.push(',');
            }
            if needs_quoting(field) {
                result.push('"');
                for c in field.chars() {
                    if c == '"' {
                        result.push_str("\"\"");
                    } else {
                        result.push(c);
                    }
                }
                result.push('"');
            } else {
                result.push_str(field);
            }
        }
        result.push('\n');
    }
    result
}

fn needs_quoting(s: &str) -> bool {
    s.contains(',') || s.contains('"') || s.contains('\r') || s.contains('\n')
}
```