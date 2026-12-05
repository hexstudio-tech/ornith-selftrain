# Hamming Distance

I'll implement the `hamming_distance` function. The key requirements are:
1. Compare characters position by position
2. Return `None` if the strings have different lengths
3. Return the count of differing positions otherwise

I'll iterate over `chars()` rather than `bytes()` so the length comparison is consistent with the character-by-character comparison (important for any multi-byte characters).

src/lib.rs
```rust
/// Return the Hamming distance between the strings,
/// or None if the lengths are mismatched.
pub fn hamming_distance(s1: &str, s2: &str) -> Option<usize> {
    if s1.chars().count() != s2.chars().count() {
        return None;
    }

    Some(
        s1.chars()
            .zip(s2.chars())
            .filter(|(a, b)| a != b)
            .count(),
    )
}
```

Cargo.toml
```toml
[package]
name = "hamming"
version = "0.1.0"
edition = "2024"

# Not all libraries from crates.io are available in Exercism's test runner.
# The full list of available libraries is here:
# https://github.com/exercism/rust-test-runner/blob/main/local-registry/Cargo.toml
[dependencies]
```

The implementation:
- First checks if the character counts differ, returning `None` if so (Hamming distance is only defined for equal-length sequences).
- Otherwise, `zip`s the two character iterators together, filters out matching pairs, and counts the remaining mismatches.