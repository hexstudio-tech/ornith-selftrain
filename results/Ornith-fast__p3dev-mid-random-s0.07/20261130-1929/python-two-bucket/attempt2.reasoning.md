The tests are passing `"one"` and `"two"` as the `start_bucket` argument, not `"bucket one"` and `"bucket two"`. So I need to handle those string values.

Also the return values use `"one"` and `"two"` for the bucket name.

Let me look at the test cases:
- `measure(7, 11, 2, "one")` → `(14, "one", 11)`
- `measure(7, 11, 2, "two")` → `(18, "two", 7)`
- `measure(6, 15, 9, "one")` → `(10, "two", 0)`

So the input uses `"one"`/`"two"` and the output uses `"one"`/`"two"`.

Let me rewrite the code to handle `"one"` and `"two"` inputs, and return `"one"`/`"two"`.

Let me update my solution.