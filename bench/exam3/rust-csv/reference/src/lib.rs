use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CsvError {
    UnclosedQuote { line: usize },
    BadQuote { line: usize },
    FieldCount { line: usize, expected: usize, found: usize },
}

impl fmt::Display for CsvError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            CsvError::UnclosedQuote { line } => write!(f, "line {line}: unclosed quote"),
            CsvError::BadQuote { line } => write!(f, "line {line}: bad quote"),
            CsvError::FieldCount { line, expected, found } => {
                write!(f, "line {line}: expected {expected} fields, found {found}")
            }
        }
    }
}

impl std::error::Error for CsvError {}

pub fn parse(text: &str) -> Result<Vec<Vec<String>>, CsvError> {
    let c: Vec<char> = text.chars().collect();
    let n = c.len();
    let (mut i, mut line) = (0, 1);
    let mut records: Vec<Vec<String>> = Vec::new();
    let mut record = Vec::new();
    let mut start = 1;
    let line_break = |i: usize| -> usize {
        if c.get(i) == Some(&'\n') { 1 } else if c.get(i) == Some(&'\r') && c.get(i + 1) == Some(&'\n') { 2 } else { 0 }
    };
    if n == 0 {
        return Ok(records);
    }
    loop {
        let mut field = String::new();
        if i < n && c[i] == '"' {
            let open = line;
            i += 1;
            loop {
                match c.get(i) {
                    None => return Err(CsvError::UnclosedQuote { line: open }),
                    Some('"') if c.get(i + 1) == Some(&'"') => {
                        field.push('"');
                        i += 2;
                    }
                    Some('"') => {
                        i += 1;
                        break;
                    }
                    Some(&ch) => {
                        line += (ch == '\n') as usize;
                        field.push(ch);
                        i += 1;
                    }
                }
            }
            if i < n && c[i] != ',' && line_break(i) == 0 {
                return Err(CsvError::BadQuote { line });
            }
        } else {
            while i < n && c[i] != ',' && line_break(i) == 0 {
                if i < n && c[i] == '"' {
                    return Err(CsvError::BadQuote { line });
                }
                field.push(c[i]);
                i += 1;
            }
        }
        record.push(field);
        if i < n && c[i] == ',' {
            i += 1;
            continue;
        }
        let expected = records.first().map_or(record.len(), |r| r.len());
        if record.len() != expected {
            return Err(CsvError::FieldCount { line: start, expected, found: record.len() });
        }
        records.push(std::mem::take(&mut record));
        i += line_break(i);
        line += 1;
        start = line;
        if i >= n {
            return Ok(records);
        }
    }
}

pub fn write(records: &[Vec<String>]) -> String {
    let mut out = String::new();
    for r in records {
        let fields: Vec<String> = r
            .iter()
            .map(|f| {
                if f.contains([',', '"', '\r', '\n']) {
                    format!("\"{}\"", f.replace('"', "\"\""))
                } else {
                    f.clone()
                }
            })
            .collect();
        out += &fields.join(",");
        out.push('\n');
    }
    out
}
