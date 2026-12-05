I'll implement the `hamming_distance` function. The logic compares characters position by position and returns `None` if the lengths differ.

src/lib.rs
```rust
/// Return the Hamming distance between the strings,
/// or None if the lengths are mismatched.
pub fn hamming_distance(s1: &str, s2: &str) -> Option<usize> {
    let c1 = s1.chars().count();
    let c2 = s2.chars().count();
    if c1 != c2 {
        return None;
    }
    Some(
        s1.chars()
            .zip(s2.chars())
            .filter(|&(a, b)| a != b)
            .count(),
    )
}
```