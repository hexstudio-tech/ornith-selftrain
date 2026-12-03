The tests failed:
```
, decimal("0.1"))
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `Debug` is not implemented for `Decimal`

error[E0277]: `Decimal` doesn't implement `Debug`
   --> tests/decimal.rs:262:5
    |
262 |     assert_eq!(decimal("0.099") + decimal("0.001"), decimal("0.1"))
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `Debug` is not implemented for `Decimal`

error[E0277]: `Decimal` doesn't implement `Debug`
   --> tests/decimal.rs:268:5
    |
268 |     assert_eq!(decimal("0.999") + decimal("0.001"), decimal("1.0"))
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `Debug` is not implemented for `Decimal`

error[E0277]: `Decimal` doesn't implement `Debug`
   --> tests/decimal.rs:275:5
    |
275 |     assert_eq!(decimal("0.01") + decimal("-0.0001"), decimal("0.0099"))
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `Debug` is not implemented for `Decimal`

error[E0277]: `Decimal` doesn't implement `Debug`
   --> tests/decimal.rs:281:5
    |
281 |     assert_eq!(decimal("0.01") - decimal("0.0001"), decimal("0.0099"))
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `Debug` is not implemented for `Decimal`

error[E0277]: `Decimal` doesn't implement `Debug`
   --> tests/decimal.rs:287:5
    |
287 |     assert_eq!(decimal("1.0") + decimal("-0.01"), decimal("0.99"))
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `Debug` is not implemented for `Decimal`

error[E0277]: `Decimal` doesn't implement `Debug`
   --> tests/decimal.rs:293:5
    |
293 |     assert_eq!(decimal("1.0") - decimal("0.01"), decimal("0.99"))
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `Debug` is not implemented for `Decimal`

error[E0277]: `Decimal` doesn't implement `Debug`
   --> tests/decimal.rs:299:5
    |
299 |     assert_eq!(decimal("1.0") + decimal("-0.99"), decimal("0.01"))
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `Debug` is not implemented for `Decimal`

error[E0277]: `Decimal` doesn't implement `Debug`
   --> tests/decimal.rs:305:5
    |
305 |     assert_eq!(decimal("1.0") - decimal("0.99"), decimal("0.01"))
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `Debug` is not implemented for `Decimal`

error[E0277]: `Decimal` doesn't implement `Debug`
   --> tests/decimal.rs:311:5
    |
311 |     assert_eq!(decimal("-1.0") + decimal("0.01"), decimal("-0.99"))
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `Debug` is not implemented for `Decimal`

error[E0277]: `Decimal` doesn't implement `Debug`
   --> tests/decimal.rs:317:5
    |
317 |     assert_eq!(decimal("0.011") + decimal("-0.001"), decimal("0.01"))
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `Debug` is not implemented for `Decimal`

error[E0277]: `Decimal` doesn't implement `Debug`
   --> tests/decimal.rs:324:5
    |
324 |     assert_eq!(decimal("0.011") - decimal("0.001"), decimal("0.01"))
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `Debug` is not implemented for `Decimal`

error[E0277]: `Decimal` doesn't implement `Debug`
   --> tests/decimal.rs:330:5
    |
330 |     assert_eq!(decimal("1.1") + decimal("-0.1"), decimal("1.0"))
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `Debug` is not implemented for `Decimal`

error[E0277]: `Decimal` doesn't implement `Debug`
   --> tests/decimal.rs:336:5
    |
336 |     assert_eq!(decimal("1.1") - decimal("0.1"), decimal("1.0"))
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `Debug` is not implemented for `Decimal`

For more information about this error, try `rustc --explain E0277`.
error: could not compile `decimal` (test "decimal") due to 86 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.