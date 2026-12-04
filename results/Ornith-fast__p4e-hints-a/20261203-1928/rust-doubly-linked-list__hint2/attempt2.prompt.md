The tests failed:
```

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 19 tests
warning: trait `AssertSend` is never used
   --> tests/doubly-linked-list.rs:300:11
    |
300 |     trait AssertSend: Send {}
    |           ^^^^^^^^^^
    |
    = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default

warning: trait `AssertSync` is never used
   --> tests/doubly-linked-list.rs:301:11
    |
301 |     trait AssertSync: Sync {}
    |           ^^^^^^^^^^

free(): double free detected in tcache 2
free(): double free detected in tcache 2
error: test failed, to rerun pass `--test doubly-linked-list`

Caused by:
  process didn't exit successfully: `/home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/rust-doubly-linked-list/target/debug/build/doubly-linked-list/64b642a5dded71d3/out/doubly_linked_list-64b642a5dded71d3 --include-ignored --quiet` (signal: 6, SIGABRT: process abort signal)

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.