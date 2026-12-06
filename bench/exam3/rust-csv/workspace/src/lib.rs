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
