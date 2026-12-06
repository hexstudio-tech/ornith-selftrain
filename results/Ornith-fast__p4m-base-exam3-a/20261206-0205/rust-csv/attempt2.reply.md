Looking at the failures, I can identify several bugs:

1. **`FieldCount` with `expected: 0`/`line: 1`**: My code used `first.len()` (the *string length* of the first field) instead of the *number of fields*.
2. **`BadQuote` on quoted fields**: `parse_field` was consuming the delimiter (comma/newline) after a quoted field, so the main loop saw a non-delimiter character and errored.
3. **UTF-8 handling**: `bytes[*i] as char` corrupts multibyte characters.

Let me rewrite with correct logic:

src/lib.rs
```rust
#[derive(Debug, PartialEq, Eq)]
pub enum CsvError {
    UnclosedQuote { line: usize },
    BadQuote { line: usize },
    FieldCount { line: usize, expected: usize, found: usize },
}

impl std::fmt::Display for CsvError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CsvError::UnclosedQuote { line } => write!(f, "line {line}: unclosed quote"),
            CsvError::BadQuote { line } => write!(f, "line {line}: bad quote"),
            CsvError::FieldCount { line, expected, found } => write!(
                f,
                "line {line}: expected {expected} fields, found {found}"
            ),
        }
    }
}

impl std::error::Error for CsvError {}

pub fn parse(text: &str) -> Result<Vec<Vec<String>>, CsvError> {
    let bytes = text.as_bytes();
    let n = bytes.len();
    let mut records: Vec<Vec<String>> = Vec::new();
    let mut line: usize = 1;
    let mut i = 0usize;
    let mut expected: Option<usize> = None;

    while i < n {
        let record_start_line = line;
        let mut fields: Vec<String> = Vec::new();

        loop {
            let value = parse_field(bytes, &mut i, &mut line)?;
            fields.push(value);

            if i >= n {
                break;
            }
            match bytes[i] {
                b',' => {
                    i += 1;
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
                    } else {
                        return Err(CsvError::BadQuote { line });
                    }
                }
                _ => {
                    return Err(CsvError::BadQuote { line });
                }
            }
        }

        match expected {
            None => expected = Some(fields.len()),
            Some(exp) => {
                if fields.len() != exp {
                    return Err(CsvError::FieldCount {
                        line: record_start_line,
                        expected: exp,
                        found: fields.len(),
                    });
                }
            }
        }

        records.push(fields);
    }

    Ok(records)
}

fn parse_field(bytes: &[u8], i: &mut usize, line: &mut usize) -> Result<String, CsvError> {
    if *i < bytes.len() && bytes[*i] == b'"' {
        let quote_line = *line;
        *i += 1;
        let mut buf: Vec<u8> = Vec::new();
        let mut closed = false;
        while *i < bytes.len() {
            match bytes[*i] {
                b'"' => {
                    if *i + 1 < bytes.len() && bytes[*i + 1] == b'"' {
                        buf.push(b'"');
                        *i += 2;
                    } else {
                        *i += 1;
                        closed = true;
                        break;
                    }
                }
                b'\n' => {
                    *line += 1;
                    buf.push(b'\n');
                    *i += 1;
                }
                c => {
                    buf.push(c);
                    *i += 1;
                }
            }
        }
        if !closed {
            return Err(CsvError::UnclosedQuote { line: quote_line });
        }
        Ok(String::from_utf8(buf).unwrap())
    } else {
        let mut buf: Vec<u8> = Vec::new();
        while *i < bytes.len() {
            match bytes[*i] {
                b'"' => return Err(CsvError::BadQuote { line: *line }),
                b',' | b'\n' | b'\r' => break,
                c => {
                    buf.push(c);
                    *i += 1;
                }
            }
        }
        Ok(String::from_utf8(buf).unwrap())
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

fn needs_quoting(field: &str) -> bool {
    field.contains(',') || field.contains('"') || field.contains('\r') || field.contains('\n')
}
```

Key fixes:
- **Field count**: `expected` now stores the first record's *number of fields* (`fields.len()`), compared against each subsequent record's field count.
- **Delimiter handling**: `parse_field` no longer consumes the trailing comma/newline — it leaves `i` pointing at the delimiter, and the main loop owns all delimiter logic (including the `\r\n` vs lone `\r` distinction and the BadQuote fallback).
- **UTF-8**: bytes are collected into a `Vec<u8>` and converted via `String::from_utf8`, preserving multibyte content.
- Removed the dead `fields.is_empty()` normalization (the loop always yields ≥1 field; an empty line naturally becomes one empty field since the unquoted reader breaks immediately at `\n`).