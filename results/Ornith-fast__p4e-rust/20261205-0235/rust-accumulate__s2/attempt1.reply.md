Looking at this task, I need to implement `accumulate` (a.k.a. `map`) manually without using the standard library's `map`/`collect`/`fmap`.

Key considerations:
- The operation must be **generic** over input and output element types (the test suite exercises squaring ints, uppercasing strings, reversing strings, etc.), so I'll make the function generic with `T`, `U`, `F`.
- The closure should take a **reference** (`&T`) so it can work with borrow-based operations like `to_uppercase()`.
- I'll iterate manually and `push` into a new `Vec` to avoid the forbidden `map`/`collect` helpers.

```rust
/// What should the type of function be?
pub fn map<T, U, F>(input: &[T], function: F) -> Vec<U>
where
    F: FnMut(&T) -> U,
{
    let mut result = Vec::with_capacity(input.len());
    for item in input {
        result.push(function(item));
    }
    result
}
```

Cargo.toml requires no changes, so I'll leave it as is:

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

**Explanation:**
- `map<T, U, F>` is generic: `T` is the input element type, `U` is the output element type, and `F` is the closure type.
- `input: &[T]` accepts both slices (`&[...]`) and vectors (via deref coercion), which matches typical test usage.
- `F: FnMut(&T) -> U` allows closures that borrow each element and produce a new value.
- I preallocate with `Vec::with_capacity` for efficiency, then loop over `input`, calling `function` on each item and `push`ing the result — no use of `.map()` or `.collect()`.