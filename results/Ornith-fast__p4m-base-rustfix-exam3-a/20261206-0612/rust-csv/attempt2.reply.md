I need to add `Display` and `Error` trait implementations for `CsvError`.

src/lib.rs
```rust
#[derive(Debug, Clone, PartialEq, Eq)]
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
            CsvError::FieldCount {
                line,
                expected,
                found,
            } => write!(f, "line {line}: expected {expected} fields, found {found}"),
        }
    }
}

impl std::error::Error for CsvError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum End {
    Comma,
    LineBreak,
    Eof,
}

fn read_field(
    chars: &mut std::iter::Peekable<std::str::Chars>,
    line: &mut usize,
) -> Result<(String, End), CsvError> {
    match chars.peek() {
        Some(&'"') => {
            chars.next(); // opening quote
            let start_line = *line;
            let mut content = String::new();
            loop {
                match chars.next() {
                    None => return Err(CsvError::UnclosedQuote { line: start_line }),
                    Some('\n') => {
                        *line += 1;
                        content.push('\n');
                    }
                    Some('\r') => {
                        if chars.peek() == Some(&'\n') {
                            chars.next();
                            *line += 1;
                            content.push('\r');
                            content.push('\n');
                        } else {
                            content.push('\r');
                        }
                    }
                    Some('"') => {
                        if chars.peek() == Some(&'"') {
                            chars.next();
                            chars.next();
                            content.push('"');
                        } else {
                            // closing quote; inspect what follows
                            match chars.peek() {
                                None => return Ok((content, End::Eof)),
                                Some(',') => {
                                    chars.next();
                                    return Ok((content, End::Comma));
                                }
                                Some('\n') => {
                                    chars.next();
                                    *line += 1;
                                    return Ok((content, End::LineBreak));
                                }
                                Some('\r') => {
                                    if chars.peek() == Some(&'\n') {
                                        chars.next();
                                        *line += 1;
                                        return Ok((content, End::LineBreak));
                                    } else {
                                        return Err(CsvError::BadQuote { line: *line });
                                    }
                                }
                                Some(_) => return Err(CsvError::BadQuote { line: *line }),
                            }
                        }
                    }
                    Some(c) => content.push(c),
                }
            }
        }
        _ => {
            let mut content = String::new();
            loop {
                match chars.next() {
                    None => return Ok((content, End::Eof)),
                    Some('\n') => {
                        *line += 1;
                        return Ok((content, End::LineBreak));
                    }
                    Some('\r') => {
                        if chars.peek() == Some(&'\n') {
                            chars.next();
                            *line += 1;
                            return Ok((content, End::LineBreak));
                        } else {
                            content.push('\r');
                        }
                    }
                    Some(',') => return Ok((content, End::Comma)),
                    Some('"') => return Err(CsvError::BadQuote { line: *line }),
                    Some(c) => content.push(c),
                }
            }
        }
    }
}

pub fn parse(text: &str) -> Result<Vec<Vec<String>>, CsvError> {
    let mut records: Vec<Vec<String>> = Vec::new();
    let mut chars = text.chars().peekable();

    if chars.peek().is_none() {
        return Ok(records);
    }

    let mut line = 1usize;
    let mut expected: Option<usize> = None;

    loop {
        let record_start_line = line;
        let mut fields: Vec<String> = Vec::new();

        let (field, mut end) = read_field(&mut chars, &mut line)?;
        fields.push(field);

        while end == End::Comma {
            let (f, e) = read_field(&mut chars, &mut line)?;
            fields.push(f);
            end = e;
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

        match end {
            End::Eof => return Ok(records),
            End::LineBreak => {
                if chars.peek().is_none() {
                    return Ok(records);
                }
            }
            End::Comma => unreachable!(),
        }
    }
}

pub fn write(records: &[Vec<String>]) -> String {
    let mut out = String::new();
    for record in records {
        for (i, field) in record.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            if field.contains(',')
                || field.contains('"')
                || field.contains('\r')
                || field.contains('\n')
            {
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