The task is to implement `map` (a.k.a. `accumulate`) without using the standard library's `map`/`collect`/`fmap`. I'll write a generic version using a basic `for` loop and `push`, which satisfies the restriction while remaining flexible for whatever types the test suite uses.

src/lib.rs
```rust
/// Apply `function` to each element of `input`, returning a new `Vec` with the results.
///
/// Implemented manually (no `Iterator::map` / `collect`) to comply with the
/// task restriction against using the standard library's transform helpers.
pub fn map<I, F, T>(input: I, mut function: F) -> Vec<T>
where
    I: IntoIterator,
    F: FnMut(I::Item) -> T,
{
    let mut result = Vec::new();
    for item in input {
        result.push(function(item));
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

Notes on the design:

- **Generic over `I: IntoIterator`** — accepts `Vec<i32>` from the example as well as slices, arrays, or any other iterable the test suite might use.
- **Generic over `T`** — the output element type can differ from the input (e.g. mapping `i32` → `i32` for squaring, or `i32` → `String`).
- **`FnMut`** — allows the closure to mutate captured state if needed.
- **No `map`/`collect`** — the transformation uses a plain `for` loop plus `Vec::push`, which are basic building blocks.