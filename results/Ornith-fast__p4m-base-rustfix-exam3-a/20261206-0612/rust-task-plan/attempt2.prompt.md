The tests failed:
```
error[E0277]: a value of type `Vec<String>` cannot be built from an iterator over elements of type `&str`
  --> src/lib.rs:84:14
   |
84 |             .collect();
   |              ^^^^^^^ value of type `Vec<String>` cannot be built from `std::iter::Iterator<Item=&str>`
   |
help: the trait `FromIterator<&str>` is not implemented for `Vec<String>`
      but trait `FromIterator<String>` is implemented for it
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/vec/mod.rs:3955:0
   = help: for that trait implementation, expected `String`, found `&str`
note: the method call chain might not have had the expected associated types
  --> src/lib.rs:25:49
   |
25 |     let task_set: BTreeSet<&str> = tasks.iter().copied().collect();
   |                                    ----- ------ ^^^^^^^^ `Iterator::Item` changed to `&str` here
   |                                    |     |
   |                                    |     `Iterator::Item` is `&&str` here
   |                                    this expression has type `&[&str]`
...
81 |             .iter()
   |              ------ `Iterator::Item` is `&&str` here
82 |             .filter(|t| !done.contains(**t))
   |              ------------------------------- `Iterator::Item` remains `&&str` here
83 |             .cloned()
   |              ^^^^^^^^ `Iterator::Item` changed to `&str` here
note: required by a bound in `collect`
  --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/iter/traits/iterator.rs:2073:4

error[E0277]: a value of type `Vec<String>` cannot be built from an iterator over elements of type `&str`
   --> src/lib.rs:136:18
    |
136 |                 .collect();
    |                  ^^^^^^^ value of type `Vec<String>` cannot be built from `std::iter::Iterator<Item=&str>`
    |
help: the trait `FromIterator<&str>` is not implemented for `Vec<String>`
      but trait `FromIterator<String>` is implemented for it
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/alloc/src/vec/mod.rs:3955:0
    = help: for that trait implementation, expected `String`, found `&str`
note: the method call chain might not have had the expected associated types
   --> src/lib.rs:93:49
    |
 93 |     let task_set: BTreeSet<&str> = tasks.iter().copied().collect();
    |                                    ----- ------ ^^^^^^^^ `Iterator::Item` changed to `&str` here
    |                                    |     |
    |                                    |     `Iterator::Item` is `&&str` here
    |                                    this expression has type `&[&str]`
...
133 |                 .iter()
    |                  ------ `Iterator::Item` is `&&str` here
134 |                 .filter(|t| !done.contains(**t))
    |                  ------------------------------- `Iterator::Item` remains `&&str` here
135 |                 .cloned()
    |                  ^^^^^^^^ `Iterator::Item` changed to `&str` here
note: required by a bound in `collect`
   --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/iter/traits/iterator.rs:2073:4

For more information about this error, try `rustc --explain E0277`.
error: could not compile `task-plan` (lib) due to 2 previous errors
error: could not compile `task-plan` (lib test) due to 2 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.