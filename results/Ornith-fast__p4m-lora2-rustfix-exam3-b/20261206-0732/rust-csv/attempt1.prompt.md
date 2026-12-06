# Task

# CSV

Implement `parse(text) -> Result<Vec<Vec<String>>, CsvError>` and `write(records) -> String` for comma-separated values.

## Reading

- Records end with `\n` or `\r\n`. A final line break does not start a new record; an empty text has no records. An empty
  line in the middle (or at the start) is a record with one empty field.
- Fields are separated by `,`. A field that starts with `"` is quoted: it ends at the next `"` that is not followed by
  another `"`; `""` inside it is one `"`; commas and line breaks inside it are part of the value. A `\r` that is not followed
  by `\n` is an ordinary character.
- Errors, the first one in the text:
  - `UnclosedQuote { line }`: a quoted field never ends; `line` is where it starts;
  - `BadQuote { line }`: a `"` inside a field that does not start with `"`, or something other than `,` or a line break
    right after the closing `"`; `line` is the line of that character;
  - `FieldCount { line, expected, found }`: a record does not have as many fields as the first one; `line` is where the
    record starts.

Lines are counted from 1, every `\n` included, also inside quoted fields.

## Writing

`write` puts every record on its own line ending with `\n`. A field is quoted only if it contains `,`, `"`, `\r` or `\n`,
and then each `"` becomes `""`. Reading what `write` produced gives the same records.

`CsvError` is a standard error comparable with `==`. It prints as `line 3: unclosed quote`, `line 2: bad quote` and
`line 4: expected 3 fields, found 2`.


# Editable files

src/lib.rs
```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CsvError {
    UnclosedQuote { line: usize },
    BadQuote { line: usize },
    FieldCount { line: usize, expected: usize, found: usize },
}

pub fn parse(text: &str) -> Result<Vec<Vec<String>>, CsvError> {
    todo!("read {text:?}")
}

pub fn write(records: &[Vec<String>]) -> String {
    todo!("write {records:?}")
}
```


# Read-only files (for reference, do not edit)

Cargo.toml
```
[package]
name = "csv"
version = "0.1.0"
edition = "2021"
```


Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.