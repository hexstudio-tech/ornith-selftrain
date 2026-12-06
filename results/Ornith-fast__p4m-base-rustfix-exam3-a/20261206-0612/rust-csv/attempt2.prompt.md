The tests failed:
```
error[E0277]: the trait bound `CsvError: std::error::Error` is not satisfied
  --> tests/csv.rs:74:14
   |
74 |     standard(&E::BadQuote { line: 2 });
   |     -------- ^^^^^^^^^^^^^^^^^^^^^^^^ the trait `std::error::Error` is not implemented for `CsvError`
   |     |
   |     required by a bound introduced by this call
   |
note: required by a bound in `standard`
  --> tests/csv.rs:73:20
   |
73 |     fn standard<T: std::error::Error>(_: &T) {}
   |                    ^^^^^^^^^^^^^^^^^ required by this bound in `standard`

error[E0599]: `CsvError` doesn't implement `std::fmt::Display`
  --> tests/csv.rs:75:45
   |
75 |     assert_eq!(E::UnclosedQuote { line: 3 }.to_string(), "line 3: unclosed quote");
   |                                             ^^^^^^^^^ method cannot be called on `CsvError` due to unsatisfied trait bounds
   |
  ::: src/lib.rs:2:1
   |
 2 | pub enum CsvError {
   | ----------------- doesn't satisfy `CsvError: ToString` or `CsvError: std::fmt::Display`
   |
   = note: the following trait bounds were not satisfied:
           `CsvError: std::fmt::Display`
           which is required by `CsvError: ToString`

error[E0599]: `CsvError` doesn't implement `std::fmt::Display`
  --> tests/csv.rs:76:40
   |
76 |     assert_eq!(E::BadQuote { line: 2 }.to_string(), "line 2: bad quote");
   |                                        ^^^^^^^^^ method cannot be called on `CsvError` due to unsatisfied trait bounds
   |
  ::: src/lib.rs:2:1
   |
 2 | pub enum CsvError {
   | ----------------- doesn't satisfy `CsvError: ToString` or `CsvError: std::fmt::Display`
   |
   = note: the following trait bounds were not satisfied:
           `CsvError: std::fmt::Display`
           which is required by `CsvError: ToString`

error[E0599]: `CsvError` doesn't implement `std::fmt::Display`
  --> tests/csv.rs:77:65
   |
77 |     assert_eq!(E::FieldCount { line: 4, expected: 3, found: 2 }.to_string(), "line 4: expected 3 fields, found 2");
   |                                                                 ^^^^^^^^^ method cannot be called on `CsvError` due to unsatisfied trait bounds
   |
  ::: src/lib.rs:2:1
   |
 2 | pub enum CsvError {
   | ----------------- doesn't satisfy `CsvError: ToString` or `CsvError: std::fmt::Display`
   |
   = note: the following trait bounds were not satisfied:
           `CsvError: std::fmt::Display`
           which is required by `CsvError: ToString`

Some errors have detailed explanations: E0277, E0599.
For more information about an error, try `rustc --explain E0277`.
error: could not compile `csv` (test "csv") due to 4 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.