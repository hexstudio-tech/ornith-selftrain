## Analysis

The task is to implement `accumulate` (also known as `map`). Looking at the template:
- It takes an input collection (`Vec<i32>`)
- It takes a function to apply
- It returns a new collection (`Vec<i32>`)

The key insight is that the function parameter must be **generic** so it can work on any element type and return any result type (the test suite covers both numbers like `x => x * x` and strings like `s => s.to_uppercase()`).

The restriction forbids using the standard library's `.map()`/`.collect()` combinators, so I'll build the result with a plain loop and `push`.

## Solution

src/lib.rs
```rust
/// Accumulate: applies `function` to each element of `input` and returns a
/// new collection containing the results, preserving order.
///
/// We deliberately avoid the standard library's `.map()`/`.collect()`
/// combinators and build the output with a basic loop instead.
pub fn map<T, U>(input: Vec<T>, function: impl Fn(T) -> U) -> Vec<U> {
    let mut result = Vec::with_capacity(input.len());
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

- **Generic signature `map<T, U>(input: Vec<T>, function: impl Fn(T) -> U) -> Vec<U>`** — this matches the template's `Vec<i32> ... -> Vec<i32>` shape while generalizing to any input element type `T` and any output type `U`. This lets the same function handle squaring integers (`i32 -> i32`) and uppercasing strings (`&str -> String`).
- **Ownership** — taking `input: Vec<T>` by value lets us iterate with `for element in input`, giving owned `T` values that pair naturally with `Fn(T) -> U`.
- **No forbidden combinators** — the body uses only `Vec::with_capacity`, a `for` loop, and `push`, avoiding `.map()`/`.collect()`/`.fmap()` entirely, satisfying the restriction.