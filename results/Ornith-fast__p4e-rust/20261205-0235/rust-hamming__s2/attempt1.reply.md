## Solution

I'll implement the Hamming distance by:
1. Checking if the two strings have equal length — if not, return `None`.
2. Otherwise, zip the characters together, count the positions where they differ.

Since DNA strands are ASCII, comparing byte lengths is equivalent to comparing character counts.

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
            .filter(|(&c1, &c2)| c1 != c2)
            .count(),
    )
}
```