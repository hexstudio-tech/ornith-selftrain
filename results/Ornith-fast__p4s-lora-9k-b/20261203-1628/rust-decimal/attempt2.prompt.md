The tests failed:
```
"1.0") - decimal("0.99"), decimal("0.01"))
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `Debug` is not implemented for `Decimal`

error[E0369]: cannot add `Decimal` to `Decimal`
   --> tests/decimal.rs:311:32
    |
311 |     assert_eq!(decimal("-1.0") + decimal("0.01"), decimal("-0.99"))
    |                --------------- ^ --------------- Decimal
    |                |
    |                Decimal
    |
note: `Decimal` does not implement `Add`
   --> src/lib.rs:2:1
    |
  2 | pub struct Decimal {
    | ^^^^^^^^^^^^^^^^^^ `Decimal` is defined in another crate

error[E0277]: `Decimal` doesn't implement `Debug`
   --> tests/decimal.rs:311:5
    |
311 |     assert_eq!(decimal("-1.0") + decimal("0.01"), decimal("-0.99"))
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `Debug` is not implemented for `Decimal`

error[E0369]: cannot add `Decimal` to `Decimal`
   --> tests/decimal.rs:317:33
    |
317 |     assert_eq!(decimal("0.011") + decimal("-0.001"), decimal("0.01"))
    |                ---------------- ^ ----------------- Decimal
    |                |
    |                Decimal
    |
note: `Decimal` does not implement `Add`
   --> src/lib.rs:2:1
    |
  2 | pub struct Decimal {
    | ^^^^^^^^^^^^^^^^^^ `Decimal` is defined in another crate

error[E0277]: `Decimal` doesn't implement `Debug`
   --> tests/decimal.rs:317:5
    |
317 |     assert_eq!(decimal("0.011") + decimal("-0.001"), decimal("0.01"))
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `Debug` is not implemented for `Decimal`

error[E0369]: cannot subtract `Decimal` from `Decimal`
   --> tests/decimal.rs:324:33
    |
324 |     assert_eq!(decimal("0.011") - decimal("0.001"), decimal("0.01"))
    |                ---------------- ^ ---------------- Decimal
    |                |
    |                Decimal
    |
note: `Decimal` does not implement `Sub`
   --> src/lib.rs:2:1
    |
  2 | pub struct Decimal {
    | ^^^^^^^^^^^^^^^^^^ `Decimal` is defined in another crate

error[E0277]: `Decimal` doesn't implement `Debug`
   --> tests/decimal.rs:324:5
    |
324 |     assert_eq!(decimal("0.011") - decimal("0.001"), decimal("0.01"))
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `Debug` is not implemented for `Decimal`

error[E0369]: cannot add `Decimal` to `Decimal`
   --> tests/decimal.rs:330:31
    |
330 |     assert_eq!(decimal("1.1") + decimal("-0.1"), decimal("1.0"))
    |                -------------- ^ --------------- Decimal
    |                |
    |                Decimal
    |
note: `Decimal` does not implement `Add`
   --> src/lib.rs:2:1
    |
  2 | pub struct Decimal {
    | ^^^^^^^^^^^^^^^^^^ `Decimal` is defined in another crate

error[E0277]: `Decimal` doesn't implement `Debug`
   --> tests/decimal.rs:330:5
    |
330 |     assert_eq!(decimal("1.1") + decimal("-0.1"), decimal("1.0"))
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `Debug` is not implemented for `Decimal`

error[E0369]: cannot subtract `Decimal` from `Decimal`
   --> tests/decimal.rs:336:31
    |
336 |     assert_eq!(decimal("1.1") - decimal("0.1"), decimal("1.0"))
    |                -------------- ^ -------------- Decimal
    |                |
    |                Decimal
    |
note: `Decimal` does not implement `Sub`
   --> src/lib.rs:2:1
    |
  2 | pub struct Decimal {
    | ^^^^^^^^^^^^^^^^^^ `Decimal` is defined in another crate

error[E0277]: `Decimal` doesn't implement `Debug`
   --> tests/decimal.rs:336:5
    |
336 |     assert_eq!(decimal("1.1") - decimal("0.1"), decimal("1.0"))
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `Debug` is not implemented for `Decimal`

Some errors have detailed explanations: E0277, E0369.
For more information about an error, try `rustc --explain E0277`.
error: could not compile `decimal` (test "decimal") due to 119 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.