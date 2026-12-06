The tests failed:
```
error[E0308]: mismatched types
  --> src/lib.rs:86:50
   |
86 |         for &dep in dependents.get(&t).unwrap_or(&[]) {
   |                                        --------- ^^^ expected `&Vec<&str>`, found `&[_; 0]`
   |                                        |
   |                                        arguments to this method are incorrect
   |
   = note: expected reference `&Vec<&str>`
              found reference `&[_; 0]`
help: the return type of this call is `&[_; 0]` due to the type of the argument passed
  --> src/lib.rs:86:21
   |
86 |         for &dep in dependents.get(&t).unwrap_or(&[]) {
   |                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^---^
   |                                                  |
   |                                                  this argument influences the return type of `unwrap_or`
note: method defined here
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/option.rs:1038:17
help: use `Option::map_or` to deref inner value of `Option`
   |
86 -         for &dep in dependents.get(&t).unwrap_or(&[]) {
86 +         for &dep in dependents.get(&t).map_or(&[], |v| v) {
   |

error[E0277]: the size for values of type `str` cannot be known at compilation time
   --> src/lib.rs:109:20
    |
109 |         .filter(|&&t| deps[t] == 0)
    |                    ^ doesn't have a size known at compile-time
    |
    = help: the trait `Sized` is not implemented for `str`
    = note: all local variables must have a statically known size

error[E0308]: mismatched types
   --> src/lib.rs:109:28
    |
109 |         .filter(|&&t| deps[t] == 0)
    |                            ^ expected `&_`, found `str`
    |
    = note: expected reference `&_`
                    found type `str`
help: consider borrowing here
    |
109 |         .filter(|&&t| deps[&t] == 0)
    |                            +

error[E0308]: mismatched types
   --> src/lib.rs:120:54
    |
120 |             for &dep in dependents.get(&t).unwrap_or(&[]) {
    |                                            --------- ^^^ expected `&Vec<&str>`, found `&[_; 0]`
    |                                            |
    |                                            arguments to this method are incorrect
    |
    = note: expected reference `&Vec<&str>`
               found reference `&[_; 0]`
help: the return type of this call is `&[_; 0]` due to the type of the argument passed
   --> src/lib.rs:120:25
    |
120 |             for &dep in dependents.get(&t).unwrap_or(&[]) {
    |                         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^---^
    |                                                      |
    |                                                      this argument influences the return type of `unwrap_or`
note: method defined here
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/option.rs:1038:17
help: use `Option::map_or` to deref inner value of `Option`
    |
120 -             for &dep in dependents.get(&t).unwrap_or(&[]) {
120 +             for &dep in dependents.get(&t).map_or(&[], |v| v) {
    |

warning: variable does not need to be mutable
  --> src/lib.rs:51:9
   |
51 |     let mut deps: BTreeMap<&'a str, usize> =
   |         ----^^^^
   |         |
   |         help: remove this `mut`
   |
   = note: `#[warn(unused_mut)]` (part of `#[warn(unused)]`) on by default

error[E0594]: cannot assign to data in a `&` reference
  --> src/lib.rs:55:9
   |
55 |         *deps.get(&a).unwrap() += 1;
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^ cannot assign

Some errors have detailed explanations: E0277, E0308, E0594.
For more information about an error, try `rustc --explain E0277`.
error: could not compile `task-plan` (lib test) due to 5 previous errors; 1 warning emitted
error: could not compile `task-plan` (lib) due to 5 previous errors; 1 warning emitted

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.