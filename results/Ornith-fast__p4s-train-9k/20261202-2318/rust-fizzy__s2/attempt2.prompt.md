The tests failed:
```
    arguments to this method are incorrect
   |
   = note: expected reference `&T`
              found reference `&<I as Iterator>::Item`
note: method defined here
  --> src/lib.rs:28:12
   |
28 |     pub fn matches(&self, t: &T) -> bool {
   |            ^^^^^^^        -----
help: consider further restricting this bound
   |
70 |         I: Iterator<Item = T>,
   |                    ++++++++++

error[E0308]: mismatched types
  --> src/lib.rs:76:17
   |
68 |       pub fn apply<I>(self, iter: I) -> impl Iterator<Item = String>
   |                    - expected this type parameter
...
76 | /                 acc.map(move |item| {
77 | |                     let mut result = String::new();
78 | |                     for m in &self.matchers {
79 | |                         if m.matches(&item) {
...  |
88 | |                 })
   | |__________________^ expected type parameter `I`, found `Map<I, {closure@lib.rs:76:25}>`
   |
   = note: expected type parameter `I`
                      found struct `Map<I, {closure@src/lib.rs:76:25: 76:36}>`

error[E0271]: expected `I` to be an iterator that yields `String`, but it yields `<I as Iterator>::Item`
  --> src/lib.rs:68:39
   |
68 |       pub fn apply<I>(self, iter: I) -> impl Iterator<Item = String>
   |                                         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `String`, found associated type
...
73 | /         self.matchers.into_iter().fold(
74 | |             iter,
75 | |             |acc, matcher| {
76 | |                 acc.map(move |item| {
...  |
89 | |             },
90 | |         )
   | |_________- return type was inferred to be `I` here
   |
   = note:       expected struct `String`
           found associated type `<I as Iterator>::Item`
note: the method call chain might not have had the expected associated types
  --> src/lib.rs:73:35
   |
73 |           self.matchers.into_iter().fold(
   |  _________-------------_-----------_^
   | |         |             |
   | |         |             `Iterator::Item` is `Matcher<T>` here
   | |         this expression has type `Vec<Matcher<T>>`
74 | |             iter,
75 | |             |acc, matcher| {
76 | |                 acc.map(move |item| {
...  |
89 | |             },
90 | |         )
   | |_________^ `Iterator::Item` changed to `<I as Iterator>::Item` here
help: consider constraining the associated type `<I as Iterator>::Item` to `String`
   |
70 |         I: Iterator<Item = String>,
   |                    +++++++++++++++

error[E0310]: the parameter type `T` may not live long enough
   --> src/lib.rs:116:22
    |
116 |         .add_matcher(Matcher::new(div_by_three, "fizz"))
    |                      ^^^^^^^^^^^^
    |                      |
    |                      the parameter type `T` must be valid for the static lifetime...
    |                      ...so that the type `T` will meet its required lifetime bounds
    |
help: consider adding an explicit lifetime bound
    |
 97 |     T: std::ops::Rem<Output = T> + PartialEq + From<u8> + Copy + 'static,
    |                                                                +++++++++

error[E0310]: the parameter type `T` may not live long enough
   --> src/lib.rs:117:22
    |
117 |         .add_matcher(Matcher::new(div_by_five, "buzz"))
    |                      ^^^^^^^^^^^^
    |                      |
    |                      the parameter type `T` must be valid for the static lifetime...
    |                      ...so that the type `T` will meet its required lifetime bounds
    |
help: consider adding an explicit lifetime bound
    |
 97 |     T: std::ops::Rem<Output = T> + PartialEq + From<u8> + Copy + 'static,
    |                                                                +++++++++

Some errors have detailed explanations: E0271, E0308, E0310.
For more information about an error, try `rustc --explain E0271`.
error: could not compile `fizzy` (lib) due to 5 previous errors
error: could not compile `fizzy` (lib test) due to 5 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.