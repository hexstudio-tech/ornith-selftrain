The tests failed:
```
error[E0308]: mismatched types
  --> src/lib.rs:91:5
   |
87 |   pub fn fizz_buzz<T>() -> Fizzy<T>
   |                    -       -------- expected `Fizzy<T>` because of return type
   |                    |
   |                    expected this type parameter
...
91 | /     Fizzy::new()
92 | |         .add_matcher(Matcher::new(|n: &u32| *n % 3 == 0, "fizz"))
93 | |         .add_matcher(Matcher::new(|n: &u32| *n % 5 == 0, "buzz"))
   | |_________________________________________________________________^ expected `Fizzy<T>`, found `Fizzy<u32>`
   |
   = note: expected struct `Fizzy<T>`
              found struct `Fizzy<u32>`

error[E0310]: the parameter type `F` may not live long enough
  --> src/lib.rs:55:28
   |
55 |           self.matchers.push(Box::new(move |value: &T| {
   |  ____________________________^
56 | |             if test(value) {
57 | |                 subs.clone()
58 | |             } else {
...  |
61 | |         }));
   | |          ^
   | |          |
   | |__________the parameter type `F` must be valid for the static lifetime...
   |            ...so that the type `F` will meet its required lifetime bounds
   |
help: consider adding an explicit lifetime bound
   |
52 |         F: Fn(&T) -> bool + 'static,
   |                           +++++++++

Some errors have detailed explanations: E0308, E0310.
For more information about an error, try `rustc --explain E0308`.
error: could not compile `fizzy` (lib test) due to 2 previous errors
error: could not compile `fizzy` (lib) due to 2 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.