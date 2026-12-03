The tests failed:
```
error[E0521]: borrowed data escapes outside of function
  --> src/lib.rs:21:13
   |
 4 |   pub fn frequency(input: &[&str], worker_count: usize) -> HashMap<char, usize> {
   |                    -----  - let's call the lifetime of this reference `'1`
   |                    |
   |                    `input` is only valid in the function body
...
21 | /             thread::spawn(move || {
22 | |                 let mut counts = HashMap::new();
23 | |                 for &text in chunk {
24 | |                     for ch in text.chars() {
...  |
30 | |                 counts
31 | |             })
   | |              ^
   | |              |
   | |______________`input` escapes the function body here
   |                argument requires that `'1` must outlive `'static`
   |
note: `'static` lifetime requirement from `spawn` introduced here
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/thread/functions.rs:125:0
  ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/thread/functions.rs:128:14
   |
   = note: lifetime requirement introduced here
  ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/thread/functions.rs:129:14
   |
   = note: lifetime requirement introduced here

error[E0521]: borrowed data escapes outside of function
  --> src/lib.rs:21:13
   |
 4 |   pub fn frequency(input: &[&str], worker_count: usize) -> HashMap<char, usize> {
   |                    -----    - let's call the lifetime of this reference `'2`
   |                    |
   |                    `input` is only valid in the function body
...
21 | /             thread::spawn(move || {
22 | |                 let mut counts = HashMap::new();
23 | |                 for &text in chunk {
24 | |                     for ch in text.chars() {
...  |
30 | |                 counts
31 | |             })
   | |              ^
   | |              |
   | |______________`input` escapes the function body here
   |                argument requires that `'2` must outlive `'static`
   |
note: `'static` lifetime requirement from `spawn` introduced here
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/thread/functions.rs:125:0
  ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/thread/functions.rs:128:14
   |
   = note: lifetime requirement introduced here
  ::: /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/thread/functions.rs:129:14
   |
   = note: lifetime requirement introduced here

For more information about this error, try `rustc --explain E0521`.
error: could not compile `parallel_letter_frequency` (lib) due to 2 previous errors
error: could not compile `parallel_letter_frequency` (lib test) due to 2 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.