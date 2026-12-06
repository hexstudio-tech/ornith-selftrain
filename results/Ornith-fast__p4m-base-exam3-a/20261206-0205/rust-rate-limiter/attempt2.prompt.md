The tests failed:
```
f06ae4752d85a4abc15bcdf/library/core/src/result.rs:558:19
   |
   = note: unsatisfied requirement introduced here: `Denied: Debug`

error[E0277]: `Denied` doesn't implement `Debug`
  --> tests/rate_limiter.rs:80:5
   |
80 |     assert_eq!(l.try_acquire("k", 2), Err(Denied::RetryAfter(667)));
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `Debug` is not implemented for `Denied`
   |
help: the trait `Debug` is conditionally implemented for `Result<T, E>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/result.rs:553:15
  ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/result.rs:558:19
   |
   = note: unsatisfied requirement introduced here: `Denied: Debug`

error[E0277]: `Denied` doesn't implement `Debug`
  --> tests/rate_limiter.rs:85:5
   |
85 |     assert_eq!(fast.try_acquire("k", 1), Err(Denied::RetryAfter(1)));
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `Debug` is not implemented for `Denied`
   |
help: the trait `Debug` is conditionally implemented for `Result<T, E>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/result.rs:553:15
  ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/result.rs:558:19
   |
   = note: unsatisfied requirement introduced here: `Denied: Debug`

error[E0277]: `Denied` doesn't implement `Debug`
  --> tests/rate_limiter.rs:91:5
   |
91 |     assert_eq!(l.try_acquire("k", 5), Err(Denied::TooMany));
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `Debug` is not implemented for `Denied`
   |
help: the trait `Debug` is conditionally implemented for `Result<T, E>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/result.rs:553:15
  ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/result.rs:558:19
   |
   = note: unsatisfied requirement introduced here: `Denied: Debug`

error[E0277]: `Denied` doesn't implement `Debug`
  --> tests/rate_limiter.rs:94:5
   |
94 |     assert_eq!(l.try_acquire("k", 5), Err(Denied::TooMany));
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `Debug` is not implemented for `Denied`
   |
help: the trait `Debug` is conditionally implemented for `Result<T, E>`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/result.rs:553:15
  ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/result.rs:558:19
   |
   = note: unsatisfied requirement introduced here: `Denied: Debug`

error[E0277]: `Denied` doesn't implement `Debug`
   --> tests/rate_limiter.rs:102:5
    |
102 |     assert_eq!(l.try_acquire("k", 2), Err(Denied::RetryAfter(1000)));
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `Debug` is not implemented for `Denied`
    |
help: the trait `Debug` is conditionally implemented for `Result<T, E>`
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/result.rs:553:15
   ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/result.rs:558:19
    |
    = note: unsatisfied requirement introduced here: `Denied: Debug`

error[E0277]: `Denied` doesn't implement `Debug`
   --> tests/rate_limiter.rs:113:5
    |
113 |     assert_eq!(l.try_acquire("k", 1), Err(Denied::RetryAfter(1000)));
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `Debug` is not implemented for `Denied`
    |
help: the trait `Debug` is conditionally implemented for `Result<T, E>`
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/result.rs:553:15
   ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/result.rs:558:19
    |
    = note: unsatisfied requirement introduced here: `Denied: Debug`

Some errors have detailed explanations: E0107, E0277.
For more information about an error, try `rustc --explain E0107`.
error: could not compile `rate-limiter` (test "rate_limiter") due to 10 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.