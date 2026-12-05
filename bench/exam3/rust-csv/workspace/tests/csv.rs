use csv::{parse, write, CsvError as E};

fn rec(rows: &[&[&str]]) -> Vec<Vec<String>> {
    rows.iter().map(|r| r.iter().map(|s| s.to_string()).collect()).collect()
}

#[test]
fn plain_records() {
    assert_eq!(parse("a,b\n1,2\n").unwrap(), rec(&[&["a", "b"], &["1", "2"]]));
    assert_eq!(parse("a,b\r\n1,2").unwrap(), rec(&[&["a", "b"], &["1", "2"]]));
    assert_eq!(parse("").unwrap(), rec(&[]));
    assert_eq!(parse("x").unwrap(), rec(&[&["x"]]));
    assert_eq!(parse(",\n,").unwrap(), rec(&[&["", ""], &["", ""]]));
    assert_eq!(parse(" a , b ").unwrap(), rec(&[&[" a ", " b "]]));
    assert_eq!(parse("a,").unwrap(), rec(&[&["a", ""]]));
}

#[test]
fn empty_lines_are_records_with_one_empty_field() {
    assert_eq!(parse("a\n\nb\n").unwrap(), rec(&[&["a"], &[""], &["b"]]));
    assert_eq!(parse("\n").unwrap(), rec(&[&[""]]));
    assert_eq!(parse("\n\n").unwrap(), rec(&[&[""], &[""]]));
    assert_eq!(parse("a\n\n").unwrap(), rec(&[&["a"], &[""]]));
}

#[test]
fn quoted_fields() {
    assert_eq!(parse("\"a,b\",c").unwrap(), rec(&[&["a,b", "c"]]));
    assert_eq!(parse("\"say \"\"hi\"\"\",x").unwrap(), rec(&[&["say \"hi\"", "x"]]));
    assert_eq!(parse("\"\",\"\"\"\"").unwrap(), rec(&[&["", "\""]]));
    assert_eq!(parse("\"two\nlines\",z\nq,w").unwrap(), rec(&[&["two\nlines", "z"], &["q", "w"]]));
    assert_eq!(parse("\"crlf\r\ninside\"\r\n").unwrap(), rec(&[&["crlf\r\ninside"]]));
    assert_eq!(parse("a\rb,c").unwrap(), rec(&[&["a\rb", "c"]]));
    assert_eq!(parse("é,\"ü\"").unwrap(), rec(&[&["é", "ü"]]));
}

#[test]
fn quote_errors() {
    assert_eq!(parse("a,\"open"), Err(E::UnclosedQuote { line: 1 }));
    assert_eq!(parse("a\nb\n\"x\n\ny"), Err(E::UnclosedQuote { line: 3 }));
    assert_eq!(parse("ab\"c"), Err(E::BadQuote { line: 1 }));
    assert_eq!(parse("x\n\"ok\"y"), Err(E::BadQuote { line: 2 }));
    assert_eq!(parse("\"a\nb\" c"), Err(E::BadQuote { line: 2 }));
    assert_eq!(parse("\"a\"\r"), Err(E::BadQuote { line: 1 }));
}

#[test]
fn field_counts() {
    assert_eq!(parse("a,b\n1\n"), Err(E::FieldCount { line: 2, expected: 2, found: 1 }));
    assert_eq!(parse("a\n\"1\n2\",3"), Err(E::FieldCount { line: 2, expected: 1, found: 2 }));
    assert_eq!(parse("a,b\n\"x\ny\",z\n1,2,3"), Err(E::FieldCount { line: 4, expected: 2, found: 3 }));
    assert_eq!(parse("a,b\n\n"), Err(E::FieldCount { line: 2, expected: 2, found: 1 }));
    assert_eq!(parse("a,b\n1\n\"x"), Err(E::FieldCount { line: 2, expected: 2, found: 1 }));
}

#[test]
fn writing_quotes_only_when_needed() {
    let r = rec(&[&["a", "b c", ""], &["1,2", "say \"hi\"", "x\ny"], &["\r", "plain", "é"]]);
    assert_eq!(write(&r), "a,b c,\n\"1,2\",\"say \"\"hi\"\"\",\"x\ny\"\n\"\r\",plain,é\n");
    assert_eq!(write(&[]), "");
}

#[test]
fn reading_back_what_was_written() {
    let r = rec(&[&["", "\"", ","], &["\n", "\r\n", "a\"b"], &["", "", ""]]);
    assert_eq!(parse(&write(&r)).unwrap(), r);
    let one = rec(&[&[""]]);
    assert_eq!(parse(&write(&one)).unwrap(), one);
}

#[test]
fn errors_print_and_are_standard() {
    fn standard<T: std::error::Error>(_: &T) {}
    standard(&E::BadQuote { line: 2 });
    assert_eq!(E::UnclosedQuote { line: 3 }.to_string(), "line 3: unclosed quote");
    assert_eq!(E::BadQuote { line: 2 }.to_string(), "line 2: bad quote");
    assert_eq!(E::FieldCount { line: 4, expected: 3, found: 2 }.to_string(), "line 4: expected 3 fields, found 2");
}
