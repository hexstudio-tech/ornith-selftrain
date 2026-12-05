# Binary Search Implementation

I'll implement the binary search with the base version for `&[i32]`, plus a generic version gated behind the `generic` feature that works on any `Ord`-able slice-like container.

The key design decision: I gate the two `find` functions with mutually exclusive `#[cfg(...)]` attributes so there's never a duplicate-name conflict — the base one compiles without the feature, the generic one with it.

src/lib.rs
```rust
/// Binary search for `key` within a sorted `array`.
///
/// Returns `Some(index)` if the key is present, or `None` otherwise.
/// The `array` must be sorted in ascending order.
#[cfg(not(feature = "generic"))]
pub fn find(array: &[i32], key: i32) -> Option<usize> {
    let mut lower = 0usize;
    let mut upper = array.len();

    while lower < upper {
        let mid = lower + (upper - lower) / 2;
        match array[mid].cmp(&key) {
            std::cmp::Ordering::Equal => return Some(mid),
            std::cmp::Ordering::Less => lower = mid + 1,
            std::cmp::Ordering::Greater => upper = mid,
        }
    }

    None
}

/// Generic binary search that works on any slice-like container of `Ord` elements.
///
/// Accepts slices, `Vec`s, and arrays. Returns `Some(index)` if `key` is present,
/// or `None` otherwise. The container must be sorted in ascending order.
#[cfg(feature = "generic")]
pub fn find<T, V>(array: T, key: V) -> Option<usize>
where
    T: AsRef<[V]>,
    V: Ord,
{
    let slice = array.as_ref();
    let mut lower = 0usize;
    let mut upper = slice.len();

    while lower < upper {
        let mid = lower + (upper - lower) / 2;
        match slice[mid].cmp(&key) {
            std::cmp::Ordering::Equal => return Some(mid),
            std::cmp::Ordering::Less => lower = mid + 1,
            std::cmp::Ordering::Greater => upper = mid,
        }
    }

    None
}
```

Cargo.toml — no changes needed (the `generic` feature is already declared):

```toml
[package]
name = "binary_search"
version = "0.1.0"
edition = "2024"

# Not all libraries from crates.io are available in Exercism's test runner.
# The full list of available libraries is here:
# https://github.com/exercism/rust-test-runner/blob/main/local-registry/Cargo.toml
[dependencies]

[features]
generic = []

[lints.clippy]
needless_borrows_for_generic_args = "allow"
```

## How it works

- I use an **exclusive-range** binary search with `lower` (inclusive) and `upper` (exclusive). The loop invariant is: the key, if present, is always in `[lower, upper)`.
- `mid = lower + (upper - lower) / 2` avoids integer overflow that `lower + upper / 2` could cause on huge slices.
- Comparisons use `Ord::cmp` returning `Ordering`, which cleanly handles all three cases and generalizes to any `Ord` type.
- The generic version takes `T: AsRef<[V]>`, which is implemented for `&[V]`, `Vec<V>`, and `[V; N]`, so a single function serves all three container types.

## Thoughts on the bonus

Making the function generic via `AsRef<[V]>` + `V: Ord` is a nice demonstration of Rust's trait system and costs almost nothing — one clean implementation handles `i32`, `&str`, `Vec`, and arrays. The code became more reusable and arguably *more* readable (the search logic is now identical regardless of element type). The only slight cost is the extra generic type parameters and bounds to reason about, but clippy stays quiet and the API ergonomics improve. It's a good example of how generic bounds can express "works on anything ordered" without duplication.