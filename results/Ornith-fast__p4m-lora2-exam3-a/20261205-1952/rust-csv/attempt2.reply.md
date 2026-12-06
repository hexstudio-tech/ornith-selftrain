The borrow checker errors come from the closure capturing `field`, `field_empty`, and `have_field`. I'll replace the closure with a regular helper function. I also realized two logic bugs: `expected` was never being set, and the field-count check read `record.len()` *after* `std::mem::take` emptied it. Let me fix all of these.

src/lib.rs
```rust
use std::error::Error;
use std::fmt;

#[derive(Debug, PartialEq, Eq)]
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

fn push_field(record: &mut Vec<String>, field: &mut Vec<u8>, field_empty: &mut bool) {
    let s = String::from_utf8(std::mem::take(field)).expect("invalid utf-8 in csv field");
    record.push(s);
    *field_empty = true;
}

pub fn parse(text: &str) -> Result<Vec<Vec<String>>, CsvError> {
    let b = text.as_bytes();
    let n = b.len();

    let mut records: Vec<Vec<String>> = Vec::new();
    let mut record: Vec<String> = Vec::new();
    let mut field: Vec<u8> = Vec::new();
    let mut in_quotes = false;
    let mut field_start_line = 1usize;
    let mut record_start_line = 1usize;
    let mut line = 1usize;
    let mut field_empty = true;
    let mut expected: Option<usize> = None;

    let mut i = 0;
    while i < n {
        let c = b[i];
        if in_quotes {
            match c {
                b'"' => {
                    if i + 1 < n {
                        match b[i + 1] {
                            b'"' => {
                                field.push(b'"');
                                i += 2;
                                continue;
                            }
                            b',' | b'\n' | b'\r' => {
                                in_quotes = false;
                                field_empty = false;
                                i += 1;
                                continue;
                            }
                            _ => return Err(CsvError::BadQuote { line }),
                        }
                    } else {
                        in_quotes = false;
                        field_empty = false;
                        i += 1;
                        continue;
                    }
                }
                b'\n' => {
                    field.push(b'\n');
                    line += 1;
                    i += 1;
                    continue;
                }
                b'\r' => {
                    if i + 1 < n && b[i + 1] == b'\n' {
                        field.push(b'\r');
                        field.push(b'\n');
                        line += 1;
                        i += 2;
                        continue;
                    } else {
                        field.push(b'\r');
                        i += 1;
                        continue;
                    }
                }
                _ => {
                    field.push(c);
                    field_empty = false;
                    i += 1;
                    continue;
                }
            }
        }

        match c {
            b',' => {
                push_field(&mut record, &mut field, &mut field_empty);
                i += 1;
            }
            b'"' => {
                if field_empty {
                    in_quotes = true;
                    field_start_line = line;
                    field_empty = false;
                    i += 1;
                } else {
                    return Err(CsvError::BadQuote { line });
                }
            }
            b'\n' => {
                push_field(&mut record, &mut field, &mut field_empty);
                let len = record.len();
                records.push(std::mem::take(&mut record));
                if expected.is_none() {
                    expected = Some(len);
                } else if len != expected.unwrap() {
                    return Err(CsvError::FieldCount {
                        line: record_start_line,
                        expected: expected.unwrap(),
                        found: len,
                    });
                }
                field_empty = true;
                line += 1;
                record_start_line = line;
                i += 1;
            }
            b'\r' => {
                if i + 1 < n && b[i + 1] == b'\n' {
                    push_field(&mut record, &mut field, &mut field_empty);
                    let len = record.len();
                    records.push(std::mem::take(&mut record));
                    if expected.is_none() {
                        expected = Some(len);
                    } else if len != expected.unwrap() {
                        return Err(CsvError::FieldCount {
                            line: record_start_line,
                            expected: expected.unwrap(),
                            found: len,
                        });
                    }
                    field_empty = true;
                    line += 1;
                    record_start_line = line;
                    i += 2;
                } else {
                    field.push(b'\r');
                    field_empty = false;
                    i += 1;
                }
            }
            _ => {
                field.push(c);
                field_empty = false;
                i += 1;
            }
        }
    }

    if in_quotes {
        return Err(CsvError::UnclosedQuote { line: field_start_line });
    }

    if !text.is_empty() && !field_empty {
        push_field(&mut record, &mut field, &mut field_empty);
        let len = record.len();
        records.push(std::mem::take(&mut record));
        if expected.is_none() {
            expected = Some(len);
        } else if len != expected.unwrap() {
            return Err(CsvError::FieldCount {
                line: record_start_line,
                expected: expected.unwrap(),
                found: len,
            });
        }
    }

    Ok(records)
}

pub fn write(records: &[Vec<String>]) -> String {
    let mut out = String::new();
    for record in records {
        for (idx, field) in record.iter().enumerate() {
            if idx > 0 {
                out.push(',');
            }
            let need_quote = field.contains(',')
                || field.contains('"')
                || field.contains('\r')
                || field.contains('\n');
            if need_quote {
                out.push('"');
                for ch in field.chars() {
                    if ch == '"' {
                        out.push_str("\"\"");
                    } else {
                        out.push(ch);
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