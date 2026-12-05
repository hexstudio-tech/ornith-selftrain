The tests failed:
```
error[E0594]: cannot assign to `counter`, as it is a captured variable in a `Fn` closure
   --> tests/accumulate.rs:101:9
    |
 97 |     let mut counter = 0;
    |         ----------- `counter` declared here, outside the closure
...
100 |     let result = map(input, |x: i64| {
    |                  ---        -------- in this closure
    |                  |
    |                  expects `Fn` instead of `FnMut`
101 |         counter += 1;
    |         ^^^^^^^^^^^^ cannot assign

For more information about this error, try `rustc --explain E0594`.
error: could not compile `accumulate` (test "accumulate") due to 1 previous error

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.