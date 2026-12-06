The tests failed:
```

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 7 tests
.. 2/7
priorities_then_subscription_order --- FAILED
stop_skips_the_rest_for_this_event_only --- FAILED
once_handlers --- FAILED
unsubscribe_from_inside_and_outside --- FAILED
subscription_order --- FAILED

failures:

---- priorities_then_subscription_order stdout ----

thread 'priorities_then_subscription_order' (99825) panicked at tests/event_bus.rs:42:5:
assertion `left == right` failed
  left: ["high2-7", "high-7", "zero2-7", "zero1-7", "low-7"]
 right: ["high-7", "high2-7", "zero1-7", "zero2-7", "low-7"]

---- stop_skips_the_rest_for_this_event_only stdout ----

thread 'stop_skips_the_rest_for_this_event_only' (99826) panicked at tests/event_bus.rs:54:5:
assertion `left == right` failed
  left: ["c1", "stop1", "c2", "stop2"]
 right: ["a1", "stop1", "a2", "stop2"]

---- once_handlers stdout ----

thread 'once_handlers' (99824) panicked at tests/event_bus.rs:93:5:
assertion `left == right` failed
  left: 2
 right: 1
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- unsubscribe_from_inside_and_outside stdout ----

thread 'unsubscribe_from_inside_and_outside' (99828) panicked at tests/event_bus.rs:70:5:
assertion `left == right` failed
  left: ["c1", "u1", "a1", "c2"]
 right: ["a1", "u1", "c1", "c2"]

---- subscription_order stdout ----

thread 'subscription_order' (99827) panicked at tests/event_bus.rs:28:5:
assertion `left == right` failed
  left: ["b1", "a1", "b2", "a2"]
 right: ["a1", "b1", "a2", "b2"]


failures:
    once_handlers
    priorities_then_subscription_order
    stop_skips_the_rest_for_this_event_only
    subscription_order
    unsubscribe_from_inside_and_outside

test result: FAILED. 2 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test event_bus`

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.