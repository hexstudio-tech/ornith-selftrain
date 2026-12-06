The tests failed:
```
error[E0599]: no method named `clone` found for mutable reference `&mut Bucket` in the current scope
   --> src/lib.rs:110:36
    |
110 |                 let mut b = bucket.clone();
    |                                    ^^^^^ method not found in `&mut Bucket`
    |
    = help: items from traits can only be used if the trait is implemented and in scope
    = note: the trait `Clone` defines an item `clone`, but is explicitly unimplemented

warning: variable does not need to be mutable
  --> src/lib.rs:95:21
   |
95 |                 let mut b = bucket.clone();
   |                     ----^
   |                     |
   |                     help: remove this `mut`
   |
   = note: `#[warn(unused_mut)]` (part of `#[warn(unused)]`) on by default

error[E0596]: cannot borrow `*b` as mutable, as it is behind a `&` reference
  --> src/lib.rs:96:17
   |
96 |                 b.refill(now, self.per_second_milli, self.capacity_milli);
   |                 ^ `b` is a `&` reference, so it cannot be borrowed as mutable
   |
help: `Bucket` doesn't implement `Clone`, so this call clones the reference `&Bucket`
  --> src/lib.rs:95:36
   |
95 |                 let mut b = bucket.clone();
   |                                    ^^^^^^^
help: consider annotating `Bucket` with `#[derive(Clone)]`
   |
11 + #[derive(Clone)]
12 | struct Bucket {
   |
help: consider specifying this binding's type
   |
95 |                 let mut b: &mut Bucket = bucket.clone();
   |                          +++++++++++++

Some errors have detailed explanations: E0596, E0599.
For more information about an error, try `rustc --explain E0596`.
error: could not compile `rate-limiter` (lib test) due to 2 previous errors; 1 warning emitted
error: could not compile `rate-limiter` (lib) due to 2 previous errors; 1 warning emitted

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.