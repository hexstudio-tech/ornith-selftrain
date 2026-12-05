The failure is in the test file: it passes a closure `|x: i64| { counter += 1; ... }` that mutates a captured `counter` variable, which requires `FnMut` rather than `Fn`. I need to relax my signature to accept `impl FnMut(T) -> U`.

src/lib.rs
```rust
/// Accumulate: applies `function` to each element of `input` and returns a
/// new collection containing the results, preserving order.
///
/// We deliberately avoid the standard library's `.map()`/`.collect()`
/// combinators and build the output with a basic loop instead.
///
/// The callback is `FnMut` so callers may mutate captured state while
/// iterating (e.g. a running counter).
pub fn map<T, U>(input: Vec<T>, function: impl FnMut(T) -> U) -> Vec<U> {
    let mut result = Vec::with_capacity(input.len());
    let mut function = function;
    for element in input {
        result.push(function(element));
    }
    result
}
```

Cargo.toml
```toml
[package]
name = "accumulate"
version = "0.1.0"
edition = "2024"

# Not all libraries from crates.io are available in Exercism's test runner.
# The full list of available libraries is here:
# https://github.com/exercism/rust-test-runner/blob/main/local-registry/Cargo.toml
[dependencies]
```

### Explanation

- The test closure captures `counter` by mutable reference and reassigns it (`counter += 1`), which makes it an `FnMut` closure, not an `Fn`. My signature required `impl Fn(T) -> U`, so the closure didn't satisfy the bound.
- Changing the bound to `impl FnMut(T) -> U` accepts any `Fn` closure too (since `Fn` ⊆ `FnMut`), while additionally allowing closures that mutate captured state.
- `let mut function = function;` is needed because calling an `FnMut` closure requires a mutable reference to it.
- Everything else stays the same: a plain loop with `Vec::with_capacity` and `push`, still avoiding `.map()`/`.collect()`/`.fmap()`.