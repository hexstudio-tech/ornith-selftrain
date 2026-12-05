The task is to calculate the Hamming distance between two DNA strands. Let me implement the `hamming_distance` function.

The function signature is:
```rust
pub fn hamming_distance(s1: &str, s2: &str) -> Option<usize>
```

It should return the number of differences between two strings of equal length, or `None` if the lengths are mismatched.

Let me implement this:

```rust
/// Return the Hamming distance between the strings,
/// or None if the lengths are mismatched.
pub fn hamming_distance(s1: &str, s2: &str) -> Option<usize> {
    let bytes1 = s1.as_bytes();
    let bytes2 = s2.as_bytes();
    
    if bytes1.len() != bytes2.len() {
        return None;
    }
    
    Some(bytes1.iter().zip(bytes2.iter()).filter(|&(a, b)| a != b).count())
}
```

This works because DNA strands are ASCII characters. But let me think about whether I should iterate over chars or bytes. Since DNA strands are C, A, G, T (all ASCII), using bytes is fine. But to be more robust with unicode, I could iterate over chars. However, the length mismatch check should probably be on characters to be consistent.

Actually, let me use chars to be safe, since the strings could contain multi-byte characters that would make byte length != char count. But for DNA strands, bytes are fine.

Let me use chars for correctness:

```rust
/// Return the Hamming distance between the strings,
/// or None if the lengths are mismatched.
pub fn hamming_distance(s1: &str, s2: &str) -> Option<usize> {
    let c1 = s1.chars();
    let c2 = s2.chars();
    
    if c1.clone().count() != c2.clone().count() {
        return None;
    }
    
    Some(c1.zip(c2).filter(|(a, b)| a != b).count())
}
```

Hmm, this iterates through twice which is a bit wasteful. Let me use a fold approach:

```rust
/// Return the Hamming distance between the strings,
/// or None if the lengths are mismatched.
pub fn hamming_distance(s1: &str, s2: &str) -> Option<usize> {
    s1.chars()
        .zip(s2.chars())
        .filter(|(a, b)| a != b)
        .count()
        .then_some(...)
}
```

Actually, a cleaner way:

```rust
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

This is clear and correct. Let me go with this.

Actually, using bytes is more efficient and works fine for DNA. But let me keep it robust with chars. Actually, let me reconsider - the simplest and most idiomatic.

Let me just use bytes since DNA is ASCII:

```rust
pub fn hamming_distance(s1: &str, s2: &str) -> Option<usize> {
    let b1 = s1.as_bytes();
    let b2 = s2.as_bytes();
    if b1.len() != b2.len() {
        return None;
    }
    Some(b1.iter().zip(b2.iter()).filter(|&(a, b)| a != b).count())
}
```

Both work. I'll go with the chars version to be safe against unicode edge cases, since the length check should be on characters for consistency.

Let me write the final file.