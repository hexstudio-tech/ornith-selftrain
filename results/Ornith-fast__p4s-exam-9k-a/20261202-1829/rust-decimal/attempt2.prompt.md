The tests failed:
```
te: required by a bound in `Ord`
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/cmp.rs:1045:0
help: consider annotating `Decimal` with `#[derive(Eq)]`
    |
 13 + #[derive(Eq)]
 14 | pub struct Decimal {
    |

error[E0277]: the trait bound `Decimal: Eq` is not satisfied
   --> src/lib.rs:168:9
    |
168 |         self.cmp(other) == Ordering::Equal
    |         ^^^^ the trait `Eq` is not implemented for `Decimal`
    |
note: required by a bound in `std::cmp::Ord::cmp`
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/cmp.rs:1063:4
help: consider annotating `Decimal` with `#[derive(Eq)]`
    |
 13 + #[derive(Eq)]
 14 | pub struct Decimal {
    |

error[E0277]: the trait bound `Decimal: Eq` is not satisfied
   --> src/lib.rs:174:14
    |
174 |         Some(self.cmp(other))
    |              ^^^^ the trait `Eq` is not implemented for `Decimal`
    |
note: required by a bound in `std::cmp::Ord::cmp`
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/cmp.rs:1063:4
help: consider annotating `Decimal` with `#[derive(Eq)]`
    |
 13 + #[derive(Eq)]
 14 | pub struct Decimal {
    |

error[E0004]: non-exhaustive patterns: `(i32::MIN..=-2_i32, _)`, `(0_i32, _)` and `(2_i32..=i32::MAX, _)` not covered
   --> src/lib.rs:126:45
    |
126 |         let (mantissa, is_negative) = match (sa, sb) {
    |                                             ^^^^^^^^ patterns `(i32::MIN..=-2_i32, _)`, `(0_i32, _)` and `(2_i32..=i32::MAX, _)` not covered
    |
    = note: the matched value is of type `(i32, i32)`
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern, a match arm with multiple or-patterns as shown, or multiple match arms
    |
138 ~             },
139 ~             (i32::MIN..=-2_i32, _) | (0_i32, _) | (2_i32..=i32::MAX, _) => todo!(),
    |

error[E0277]: `Decimal` doesn't implement `Debug`
   --> src/lib.rs:306:9
    |
306 |         assert_eq!(d("0.1") + d("0.2"), d("0.3"));
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `Debug` is not implemented for `Decimal`
    |
help: consider annotating `Decimal` with `#[derive(Debug)]`
    |
 13 + #[derive(Debug)]
 14 | pub struct Decimal {
    |

error[E0277]: `Decimal` doesn't implement `Debug`
   --> src/lib.rs:307:9
    |
307 |         assert_eq!(d("1.5") - d("0.5"), d("1.0"));
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `Debug` is not implemented for `Decimal`
    |
help: consider annotating `Decimal` with `#[derive(Debug)]`
    |
 13 + #[derive(Debug)]
 14 | pub struct Decimal {
    |

error[E0277]: `Decimal` doesn't implement `Debug`
   --> src/lib.rs:308:9
    |
308 |         assert_eq!(d("2.5") * d("2.0"), d("5.0"));
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `Debug` is not implemented for `Decimal`
    |
help: consider annotating `Decimal` with `#[derive(Debug)]`
    |
 13 + #[derive(Debug)]
 14 | pub struct Decimal {
    |

error[E0277]: `Decimal` doesn't implement `Debug`
   --> src/lib.rs:313:9
    |
313 |         assert_eq!(d("-0.1") + d("0.1"), d("0"));
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `Debug` is not implemented for `Decimal`
    |
help: consider annotating `Decimal` with `#[derive(Debug)]`
    |
 13 + #[derive(Debug)]
 14 | pub struct Decimal {
    |

error[E0277]: `Decimal` doesn't implement `Debug`
   --> src/lib.rs:314:9
    |
314 |         assert_eq!(d("-3.0") * d("2.0"), d("-6.0"));
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `Debug` is not implemented for `Decimal`
    |
help: consider annotating `Decimal` with `#[derive(Debug)]`
    |
 13 + #[derive(Debug)]
 14 | pub struct Decimal {
    |

Some errors have detailed explanations: E0004, E0277.
For more information about an error, try `rustc --explain E0004`.
error: could not compile `decimal` (lib) due to 4 previous errors
error: could not compile `decimal` (lib test) due to 14 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.