The tests failed:
```
error[E0599]: no method named `clone` found for enum `PlanError` in the current scope
  --> tests/task_plan.rs:65:46
   |
65 |     assert_eq!(plan(&tasks, &needs), Err(all.clone()));
   |                                              ^^^^^ method not found in `PlanError`

For more information about this error, try `rustc --explain E0599`.
error: could not compile `task-plan` (test "task_plan") due to 1 previous error

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.