Looking at this task, I need to implement binary search. Let me provide a clean implementation that works for the basic case and also supports the generic bonus (working on any `Ord` elements, slices, arrays, and `Vec`s).

src/lib.rs
```rust
use std::cmp::Ordering;

/// Finds the index of `key` in a sorted `array` using binary search.
///
/// Works on any slice of `Ord`-able elements (slices, arrays, `Vec`s) and
/// compares against a key of a compatible comparable type.
/// Returns `Some(index)` if found, otherwise `None`.
pub fn find<T, U>(array: &[T], key: U) -> Option<usize>
where
    T: Ord,
    T: PartialOrd<U>,
{
    let (mut left, mut right) = (0, array.len());

    while left < right {
        // Compute the middle index without risking integer overflow.
        let mid = left + (right - left) / 2;

        match array[mid].cmp(&key) {
            Ordering::Equal => return Some(mid),
            Ordering::Less => left = mid + 1,
            Ordering::Greater => right = mid,
        }
    }

    None
}
```

Cargo.toml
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

## Notes on the implementation

**Core algorithm:** I use an inclusive-exclusive `[left, right)` window. Each iteration computes the middle index (using `left + (right - left) / 2` to avoid overflow), compares, and narrows the window. When `left == right` the window is empty, so we return `None`.

**Why the generic signature works for the bonus:**
- `array: &[T]` — passing `&[i32; N]` (array) or `&Vec<T>` coerces to `&[T]` via deref coercion, so arrays, slices, and `Vec`s all work.
- `T: Ord` ensures elements can be ordered.
- `T: PartialOrd<U>` lets the key be a *different but comparable* type. This is what makes `find(&vec_of_strings, "c")` compile, since `String: PartialOrd<&str>` is implemented in the standard library.

**On the bonus experiment:** Making the function generic did make the code cleaner — the same loop serves every test case, removing the need for type-specific handling. The only real "cost" is slightly more complex bounds (`T: PartialOrd<U>`), but it's a worthwhile trade-off for flexibility. The one caveat is that `PartialOrd<U>` is a weaker guarantee than `Ord` on the key, so the comparison is only meaningful when the ordering between `T` and `U` is actually consistent — which holds for the intended use cases (same type, or `String`/`&str`).