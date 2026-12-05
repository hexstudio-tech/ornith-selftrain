Looking at this problem, I need to implement a `Triangle` that determines if it's equilateral, isosceles, or scalene. The "Non-integer lengths" section suggests using generics so the same code handles both integers and floats.

My design:
- Make `Triangle<T>` generic over a numeric type `T` supporting `Add`, `PartialEq`, `PartialOrd`, and `Copy`.
- Validate using the triangle inequality plus a positivity check. For positivity, I use the trick that a side `s` is zero iff `s + s == s` (works generically without needing a `Zero` trait), and negatives are caught by the triangle inequality.

```rust
use std::ops::Add;

pub struct Triangle<T> {
    sides: [T; 3],
}

impl<T> Triangle<T>
where
    T: Copy + PartialEq + PartialOrd + Add<Output = T>,
{
    pub fn build(sides: [T; 3]) -> Option<Triangle<T>> {
        if !is_valid(&sides) {
            return None;
        }
        Some(Triangle { sides })
    }

    pub fn is_equilateral(&self) -> bool {
        self.sides[0] == self.sides[1] && self.sides[1] == self.sides[2]
    }

    pub fn is_scalene(&self) -> bool {
        self.sides[0] != self.sides[1]
            && self.sides[1] != self.sides[2]
            && self.sides[0] != self.sides[2]
    }

    pub fn is_isosceles(&self) -> bool {
        self.sides[0] == self.sides[1]
            || self.sides[1] == self.sides[2]
            || self.sides[0] == self.sides[2]
    }
}

/// A set of sides forms a valid triangle if:
/// - the sum of any two sides is >= the third (triangle inequality), and
/// - every side has length > 0.
///
/// A side `s` is zero exactly when `s + s == s`, which lets us test
/// positivity generically without needing a `Zero` trait. Any negative
/// side is already excluded by the triangle inequality.
fn is_valid<T>(sides: &[T; 3]) -> bool
where
    T: Copy + PartialEq + PartialOrd + Add<Output = T>,
{
    let [a, b, c] = sides;

    if !(*a + *b >= *c && *b + *c >= *a && *a + *c >= *b) {
        return false;
    }

    if *a + *a == *a || *b + *b == *b || *c + *c == *c {
        return false;
    }

    true
}
```

Cargo.toml requires no changes (the `generic` feature is already declared and my implementation works for every `T` regardless of the flag):

```toml
[package]
name = "triangle"
version = "0.1.0"
edition = "2024"

# Not all libraries from crates.io are available in Exercism's test runner.
# The full list of available libraries is here:
# https://github.com/exercism/rust-test-runner/blob/main/local-registry/Cargo.toml
[dependencies]

[features]
generic = []
```