The issue is that `.zip()` yields `(char, char)` tuples, and `filter`'s closure receives `&(char, char)`. The pattern `(&c1, &c2)` incorrectly expects the tuple elements to be references. I'll fix the pattern to correctly destructure the tuple.

src/lib.rs
```rust
/// Return the Hamming distance between the strings,
/// or None if the lengths are mismatched.
pub fn hamming_distance(s1: &str, s2: &str) -> Option<usize> {
    if s1.len() != s2.len() {
        return None;
    }
    Some(
        s1.chars()
            .zip(s2.chars())
            .filter(|(c1, c2)| c1 != c2)
            .count(),
    )
}
```

In this version, `filter` receives `&(char, char)`, and the pattern `(c1, c2)` binds `c1` and `c2` as `&char`. Comparing `c1 != c2` works because `&char` implements `PartialEq`.