The tests failed:
```
 ----------- borrow occurs due to use in closure
...
106 |                 push_field();
    |                 ---------- borrow later used here
...
150 |                     field_empty = true;
    |                     ^^^^^^^^^^^^^^^^^^ `field_empty` is assigned to here but it was already borrowed

error[E0506]: cannot assign to `have_field` because it is borrowed
   --> src/lib.rs:151:21
    |
 40 |     let mut push_field = || {
    |                          -- `have_field` is borrowed here
...
 45 |         have_field = true;
    |         ---------- borrow occurs due to use in closure
...
106 |                 push_field();
    |                 ---------- borrow later used here
...
151 |                     have_field = false;
    |                     ^^^^^^^^^^^^^^^^^^ `have_field` is assigned to here but it was already borrowed

error[E0499]: cannot borrow `field` as mutable more than once at a time
   --> src/lib.rs:156:21
    |
 40 |     let mut push_field = || {
    |                          -- first mutable borrow occurs here
 41 |         let s = String::from_utf8(field.clone()).expect("invalid utf-8 in csv field");
 42 |         field.clear();
    |         ----- first borrow occurs due to use of `field` in closure
...
106 |                 push_field();
    |                 ---------- first borrow later used here
...
156 |                     field.push(b'\r');
    |                     ^^^^^ second mutable borrow occurs here

error[E0506]: cannot assign to `field_empty` because it is borrowed
   --> src/lib.rs:157:21
    |
 40 |     let mut push_field = || {
    |                          -- `field_empty` is borrowed here
...
 43 |         field_empty = true;
    |         ----------- borrow occurs due to use in closure
...
106 |                 push_field();
    |                 ---------- borrow later used here
...
157 |                     field_empty = false;
    |                     ^^^^^^^^^^^^^^^^^^^ `field_empty` is assigned to here but it was already borrowed

error[E0499]: cannot borrow `field` as mutable more than once at a time
   --> src/lib.rs:162:17
    |
 40 |     let mut push_field = || {
    |                          -- first mutable borrow occurs here
 41 |         let s = String::from_utf8(field.clone()).expect("invalid utf-8 in csv field");
 42 |         field.clear();
    |         ----- first borrow occurs due to use of `field` in closure
...
106 |                 push_field();
    |                 ---------- first borrow later used here
...
162 |                 field.push(c);
    |                 ^^^^^ second mutable borrow occurs here

error[E0506]: cannot assign to `field_empty` because it is borrowed
   --> src/lib.rs:163:17
    |
 40 |     let mut push_field = || {
    |                          -- `field_empty` is borrowed here
...
 43 |         field_empty = true;
    |         ----------- borrow occurs due to use in closure
...
106 |                 push_field();
    |                 ---------- borrow later used here
...
163 |                 field_empty = false;
    |                 ^^^^^^^^^^^^^^^^^^^ `field_empty` is assigned to here but it was already borrowed

error[E0503]: cannot use `have_field` because it was mutably borrowed
   --> src/lib.rs:173:28
    |
 40 |     let mut push_field = || {
    |                          -- `have_field` is borrowed here
...
 45 |         have_field = true;
    |         ---------- borrow occurs due to use of `have_field` in closure
...
173 |     if !text.is_empty() && have_field {
    |                            ^^^^^^^^^^ use of borrowed `have_field`
174 |         push_field();
    |         ---------- borrow later used here

Some errors have detailed explanations: E0499, E0502, E0503, E0506.
For more information about an error, try `rustc --explain E0499`.
error: could not compile `csv` (lib) due to 24 previous errors; 1 warning emitted
error: could not compile `csv` (lib test) due to 24 previous errors; 1 warning emitted

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.