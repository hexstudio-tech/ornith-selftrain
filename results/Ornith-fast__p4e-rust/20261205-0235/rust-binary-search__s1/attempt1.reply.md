## Analysis

The task is to implement binary search without using the standard library's `binary_search` method. I need to:

1. Implement the base `find` for `&[i32]`
2. Optionally make it generic over any `AsRef<[T]>` slice where `T: Ord`, and support `Vec`/arrays

The key insight for the generic version is using `AsRef<[T]>` as the bound — this lets the same function accept `&[i32]`, `Vec<i32>`, `[i32; N]`, `&[&str]`, etc. I'll use conditional compilation so the concrete signature is preserved when the `generic` feature is off, and the generic one is used when it's on.

The binary search itself uses the `low`/`high` half-open interval approach with `mid = low + (high - low) / 2` (overflow-safe), comparing via `Ord::cmp`.

## Changes

Only `src/lib.rs` needs modification (the `generic` feature already exists in `Cargo.toml`).

src/lib.rs
```rust
/// Searches for `key` in a sorted `array` using binary search.
///
/// Returns the index of `key` if found, otherwise `None`.
/// Works on any slice-like container (`&[T]`, `Vec<T>`, `[T; N]`, ...) whose
/// elements implement `Ord`.
#[cfg(feature = "generic")]
pub fn find<S: AsRef<[T]>, T: Ord>(array: S, key: T) -> Option<usize> {
    let slice = array.as_ref();
    let (mut low, mut high) = (0usize, slice.len());

    while low < high {
        let mid = low + (high - low) / 2;
        match slice[mid].cmp(&key) {
            std::cmp::Ordering::Equal => return Some(mid),
            std::cmp::Ordering::Less => low = mid + 1,
            std::cmp::Ordering::Greater => high = mid,
        }
    }

    None
}

/// Searches for `key` in a sorted slice of `i32` using binary search.
///
/// Returns the index of `key` if found, otherwise `None`.
#[cfg(not(feature = "generic"))]
pub fn find(array: &[i32], key: i32) -> Option<usize> {
    let (mut low, mut high) = (0usize, array.len());

    while low < high {
        let mid = low + (high - low) / 2;
        match array[mid].cmp(&key) {
            std::cmp::Ordering::Equal => return Some(mid),
            std::cmp::Ordering::Less => low = mid + 1,
            std::cmp::Ordering::Greater => high = mid,
        }
    }

    None
}
```

## Verification

Tracing the example `[4, 8, 12, 16, 23, 28, 32]`, `key = 23`:
- `low=0, high=7` → `mid=3` (16), `23 > 16` → `low=4`
- `low=4, high=7` → `mid=5` (28), `23 < 28` → `high=5`
- `low=4, high=5` → `mid=4` (23), equal → `Some(4)` ✓

Edge cases: empty slice (`low==high==0`) skips the loop → `None`; single-element arrays work correctly.

Running the bonus tests:
```bash
cargo test --features generic
```