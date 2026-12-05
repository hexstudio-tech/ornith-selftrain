The error is because `cmp` (from `Ord`) expects a `&T`, but I'm passing `&U`. Since I want to compare `T` with a potentially different type `U`, I should use `partial_cmp`, which is provided by `PartialOrd<U>` and compares against `&U`.

src/lib.rs
```rust
use std::cmp::Ordering;

/// Finds the index of `key` in a sorted `array` using binary search.
///
/// Works on any slice of `Ord`-able elements (slices, arrays, `Vec`s) and
/// compares against a key of a comparable type.
/// Returns `Some(index)` if found, otherwise `None`.
pub fn find<T, U>(array: &[T], key: U) -> Option<usize>
where
    T: PartialOrd<U>,
{
    let (mut left, mut right) = (0, array.len());

    while left < right {
        // Compute the middle index without risking integer overflow.
        let mid = left + (right - left) / 2;

        match array[mid].partial_cmp(&key) {
            Some(Ordering::Equal) => return Some(mid),
            Some(Ordering::Less) => left = mid + 1,
            Some(Ordering::Greater) => right = mid,
            // Incomparable element (e.g. NaN); treat as not found.
            None => return None,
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

The fix: `PartialOrd::partial_cmp(&key)` takes a reference to the *other* comparable type `U`, which is exactly what we want when comparing `T` against `U`. It returns `Option<Ordering>`, so I handle the `None` case (incomparable values like `NaN`) by returning `None`. The bounds were simplified to just `T: PartialOrd<U>` since `partial_cmp` only requires that.