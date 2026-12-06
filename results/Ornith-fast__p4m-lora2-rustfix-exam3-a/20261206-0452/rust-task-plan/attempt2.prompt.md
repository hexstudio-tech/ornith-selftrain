The tests failed:
```
error[E0382]: borrow of moved value: `round`
   --> src/lib.rs:134:18
    |
114 |         let mut round: Vec<String> = task_set
    |             --------- move occurs because `round` has type `Vec<String>`, which does not implement the `Copy` trait
...
132 |         rounds.push(round);
    |                     ----- value moved here
133 |
134 |         for t in &round {
    |                  ^^^^^^ value borrowed here after move
    |
help: consider cloning the value if the performance cost is acceptable
    |
132 |         rounds.push(round.clone());
    |                          ++++++++

For more information about this error, try `rustc --explain E0382`.
error: could not compile `task-plan` (lib) due to 1 previous error
error: could not compile `task-plan` (lib test) due to 1 previous error

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.