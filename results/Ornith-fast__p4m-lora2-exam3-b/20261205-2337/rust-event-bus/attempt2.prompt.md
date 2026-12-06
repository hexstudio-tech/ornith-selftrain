The tests failed:
```
error[E0507]: cannot move out of `flow`, a captured variable in an `FnMut` closure
  --> tests/event_bus.rs:11:9
   |
 7 | fn recorder(log: &Log, name: &'static str, flow: Flow) -> impl FnMut(&i32) -> Flow + 'static {
   |                                            ----  ---- move occurs because `flow` has type `Flow`, which does not implement the `Copy` trait
   |                                            |
   |                                            captured outer variable
 8 |     let log = log.clone();
 9 |     move |e| {
   |     -------- captured by this `FnMut` closure
10 |         log.borrow_mut().push(format!("{name}{e}"));
11 |         flow
   |         ^^^^ `flow` is moved here
   |
   = help: `Fn` and `FnMut` closures require captured values to be able to be consumed multiple times, but `FnOnce` closures may consume them only once

error[E0277]: `Id` doesn't implement `Debug`
  --> tests/event_bus.rs:79:5
   |
79 |     assert_ne!(a, b);
   |     ^^^^^^^^^^^^^^^^ the trait `Debug` is not implemented for `Id`

Some errors have detailed explanations: E0277, E0507.
For more information about an error, try `rustc --explain E0277`.
error: could not compile `event-bus` (test "event_bus") due to 3 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.