Looking at this task, I need to implement a generic `Triangle<T>` that validates triangles and classifies them. I'll use trait bounds to support both integers and floats.

Let me analyze the requirements:
- `build` must reject invalid triangles (sides ≤ 0, or violating triangle inequality)
- Need `Copy` (to extract array elements), `PartialOrd` (comparisons), `Add` (triangle inequality), and a zero value (via `Default`, which is 0 for all numeric types)

```rust
path/src/lib.rs
```
```rust
use std::ops::Add;

/// A triangle with three sides of type `T`.
pub struct Triangle<T> {
    sides: [T; 3],
}

impl<T> Triangle<T>
where
    T: Copy + PartialOrd + Add<Output = T> + Default,
{
    /// Construct a new `Triangle` from the given sides.
    /// Returns `None` if the sides do not form a valid triangle.
    pub fn build(sides: [T; 3]) -> Option<Triangle<T>> {
        let zero = T::default();
        let [a, b, c] = sides;

        // All sides must have length > 0.
        if a <= zero || b <= zero || c <= zero {
            return None;
        }

        // The sum of any two sides must be >= the length of the third side.
        if a + b < c || a + c < b || b + c < a {
            return None;
        }

        Some(Triangle { sides })
    }

    /// Returns `true` if all three sides are equal.
    pub fn is_equilateral(&self) -> bool {
        self.sides[0] == self.sides[1] && self.sides[1] == self.sides[2]
    }

    /// Returns `true` if all three sides are different.
    pub fn is_scalene(&self) -> bool {
        self.sides[0] != self.sides[1]
            && self.sides[1] != self.sides[2]
            && self.sides[0] != self.sides[2]
    }

    /// Returns `true` if at least two sides are equal.
    pub fn is_isosceles(&self) -> bool {
        self.sides[0] == self.sides[1]
            || self.sides[1] == self.sides[2]
            || self.sides[0] == self.sides[2]
    }
}
```

**Explanation of the design:**

- **Generics**: `Triangle<T>` lets a single implementation serve all numeric types. The trait bounds `Copy + PartialOrd + Add<Output = T> + Default` provide exactly what's needed:
  - `Copy` lets me destructure the array into `a`, `b`, `c` by value.
  - `PartialOrd` (which implies `PartialEq`) enables the `<`/`==` comparisons.
  - `Add<Output = T>` enables the `a + b` triangle-inequality checks.
  - `Default` yields the zero value (`0`/`0.0`) for the positivity check.

- **Validation**: `build` returns `None` if any side is `<= 0`, or if any two sides sum to less than the third (`a + b < c` etc.), which covers the triangle inequality.

- **Classification**: straightforward comparisons over the stored sides.

This compiles cleanly for both the integer base tests (e.g. `i32`/`u64`) and the floating-point tests enabled by `--features generic` (e.g. `f64`), since all these types satisfy the trait bounds.