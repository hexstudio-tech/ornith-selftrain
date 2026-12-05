The tests failed:
```
error[E0308]: mismatched types
  --> src/lib.rs:66:9
   |
65 |       pub fn grade(&self, grade: u32) -> Vec<String> {
   |                                          ----------- expected `Vec<String>` because of return type
66 | /         self.students_by_grade
67 | |             .get(&grade)
68 | |             .cloned()
69 | |             .unwrap_or_default()
   | |________________________________^ expected `Vec<String>`, found `BTreeSet<String>`
   |
   = note: expected struct `Vec<String>`
              found struct `BTreeSet<String>`

For more information about this error, try `rustc --explain E0308`.
error: could not compile `grade_school` (lib test) due to 1 previous error
error: could not compile `grade_school` (lib) due to 1 previous error

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.