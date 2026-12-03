The tests failed:
```
error[E0597]: `all_chars` does not live long enough
  --> src/lib.rs:22:32
   |
14 |       let all_chars: Vec<char> = input.iter().flat_map(|line| line.chars()).collect();
   |           --------- binding `all_chars` declared here
...
22 |       let chunks: Vec<&[char]> = all_chars.chunks(chunk_size).collect();
   |                                  ^^^^^^^^^ borrowed value does not live long enough
...
28 | /             thread::spawn(move || {
29 | |                 let mut local_counts: HashMap<char, usize> = HashMap::new();
30 | |                 for ch in chunk {
31 | |                     if ch.is_alphabetic() {
...  |
38 | |                 local_counts
39 | |             })
   | |______________- argument requires that `all_chars` is borrowed for `'static`
...
52 |   }
   |   - `all_chars` dropped here while still borrowed
   |
note: requirements that the value outlives `'static` introduced here
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/iter/traits/iterator.rs:834:11

For more information about this error, try `rustc --explain E0597`.
error: could not compile `parallel_letter_frequency` (lib) due to 1 previous error
error: could not compile `parallel_letter_frequency` (lib test) due to 1 previous error

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.