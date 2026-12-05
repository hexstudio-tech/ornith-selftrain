The error is coming from the test file, not my code. The test uses a closure `|x: i64| { counter += 1; ... }` that mutates a captured variable `counter`, which requires `FnMut`, but my `map` function signature uses `impl Fn(T) -> U`.

So I need to change my signature to accept `impl FnMut(T) -> U` instead of `impl Fn(T) -> U`.

Let me update the code.