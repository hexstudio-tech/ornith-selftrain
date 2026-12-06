The tests failed:
```
uire("a".to_string(), 1).unwrap();
    |                      ++++++++++++

error[E0308]: mismatched types
   --> tests/rate_limiter.rs:122:19
    |
122 |     l.try_acquire("b", 2).unwrap();
    |       ----------- ^^^ expected `String`, found `&str`
    |       |
    |       arguments to this method are incorrect
    |
note: method defined here
   --> src/lib.rs:54:12
    |
 54 |     pub fn try_acquire(&mut self, key: K, n: u64) -> Result<(), Denied> {
    |            ^^^^^^^^^^^
help: try using a conversion method
    |
122 |     l.try_acquire("b".to_string(), 2).unwrap();
    |                      ++++++++++++

error[E0308]: mismatched types
   --> tests/rate_limiter.rs:123:19
    |
123 |     l.try_acquire("c", 0).unwrap();
    |       ----------- ^^^ expected `String`, found `&str`
    |       |
    |       arguments to this method are incorrect
    |
note: method defined here
   --> src/lib.rs:54:12
    |
 54 |     pub fn try_acquire(&mut self, key: K, n: u64) -> Result<(), Denied> {
    |            ^^^^^^^^^^^
help: try using a conversion method
    |
123 |     l.try_acquire("c".to_string(), 0).unwrap();
    |                      ++++++++++++

error[E0308]: mismatched types
   --> tests/rate_limiter.rs:128:25
    |
128 |     assert_eq!(l.tokens("b"), 1);
    |                  ------ ^^^ expected `&String`, found `&str`
    |                  |
    |                  arguments to this method are incorrect
    |
    = note: expected reference `&String`
               found reference `&'static str`
note: method defined here
   --> src/lib.rs:41:12
    |
 41 |     pub fn tokens(&self, key: &K) -> u64 {
    |            ^^^^^^

error[E0308]: mismatched types
   --> tests/rate_limiter.rs:129:25
    |
129 |     assert_eq!(l.tokens("a"), 2);
    |                  ------ ^^^ expected `&String`, found `&str`
    |                  |
    |                  arguments to this method are incorrect
    |
    = note: expected reference `&String`
               found reference `&'static str`
note: method defined here
   --> src/lib.rs:41:12
    |
 41 |     pub fn tokens(&self, key: &K) -> u64 {
    |            ^^^^^^

error[E0308]: mismatched types
   --> tests/rate_limiter.rs:135:19
    |
135 |     l.try_acquire("k", 1_000_000).unwrap();
    |       ----------- ^^^ expected `String`, found `&str`
    |       |
    |       arguments to this method are incorrect
    |
note: method defined here
   --> src/lib.rs:54:12
    |
 54 |     pub fn try_acquire(&mut self, key: K, n: u64) -> Result<(), Denied> {
    |            ^^^^^^^^^^^
help: try using a conversion method
    |
135 |     l.try_acquire("k".to_string(), 1_000_000).unwrap();
    |                      ++++++++++++

error[E0308]: mismatched types
   --> tests/rate_limiter.rs:137:25
    |
137 |     assert_eq!(l.tokens("k"), 1_000_000);
    |                  ------ ^^^ expected `&String`, found `&str`
    |                  |
    |                  arguments to this method are incorrect
    |
    = note: expected reference `&String`
               found reference `&'static str`
note: method defined here
   --> src/lib.rs:41:12
    |
 41 |     pub fn tokens(&self, key: &K) -> u64 {
    |            ^^^^^^

error[E0308]: mismatched types
   --> tests/rate_limiter.rs:138:30
    |
138 |     assert_eq!(l.try_acquire("k", 1_000_000), Ok(()));
    |                  ----------- ^^^ expected `String`, found `&str`
    |                  |
    |                  arguments to this method are incorrect
    |
note: method defined here
   --> src/lib.rs:54:12
    |
 54 |     pub fn try_acquire(&mut self, key: K, n: u64) -> Result<(), Denied> {
    |            ^^^^^^^^^^^
help: try using a conversion method
    |
138 |     assert_eq!(l.try_acquire("k".to_string(), 1_000_000), Ok(()));
    |                                 ++++++++++++

For more information about this error, try `rustc --explain E0308`.
error: could not compile `rate-limiter` (test "rate_limiter") due to 43 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.