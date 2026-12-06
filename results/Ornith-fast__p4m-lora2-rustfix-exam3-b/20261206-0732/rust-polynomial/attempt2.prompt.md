The tests failed:
```
error[E0637]: `&` without an explicit lifetime name cannot be used here
   --> src/lib.rs:203:28
    |
203 |         I: Iterator<Item = &Poly>,
    |                            ^ explicit lifetime name needed here
    |
help: consider introducing a named lifetime parameter
    |
201 ~     fn sum<'a, I>(iter: I) -> Poly
202 |     where
203 ~         I: Iterator<Item = &'a Poly>,
    |

error[E0405]: cannot find trait `Sum` in this scope
   --> src/lib.rs:191:6
    |
191 | impl Sum<Poly> for Poly {
    |      ^^^ not found in this scope
    |
note: similarly named trait `Sub` defined here
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/ops/arith.rs:188:0
help: a trait with a similar name exists
    |
191 - impl Sum<Poly> for Poly {
191 + impl Sub<Poly> for Poly {
    |
help: consider importing this trait
    |
  1 + use std::iter::Sum;
    |

error[E0405]: cannot find trait `Sum` in this scope
   --> src/lib.rs:200:6
    |
200 | impl Sum<&Poly> for Poly {
    |      ^^^ not found in this scope
    |
note: similarly named trait `Sub` defined here
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/ops/arith.rs:188:0
help: a trait with a similar name exists
    |
200 - impl Sum<&Poly> for Poly {
200 + impl Sub<&Poly> for Poly {
    |
help: consider importing this trait
    |
  1 + use std::iter::Sum;
    |

Some errors have detailed explanations: E0405, E0637.
For more information about an error, try `rustc --explain E0405`.
error: could not compile `polynomial` (lib) due to 3 previous errors
error: could not compile `polynomial` (lib test) due to 3 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.