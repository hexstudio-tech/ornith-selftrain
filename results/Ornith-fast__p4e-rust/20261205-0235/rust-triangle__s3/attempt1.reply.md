Looking at this task, I need to:
1. Store the sides in the `Triangle` struct
2. Validate in `build` (all sides > 0, triangle inequality)
3. Classify via the three methods
4. Support generics for the `generic` feature flag (with a `Zero` helper trait since std has no built-in zero trait)

I'll use conditional compilation so the base tests get a concrete `u64`-based `Triangle` while the `generic` feature enables a fully generic `Triangle<T>`.

src/lib.rs
```rust
use std::ops::Add;

#[cfg(feature = "generic")]
pub struct Triangle<T> {
    sides: [T; 3],
}

#[cfg(not(feature = "generic"))]
pub struct Triangle {
    sides: [u64; 3],
}

#[cfg(feature = "generic")]
impl<T> Triangle<T>
where
    T: Copy + PartialOrd + Add<Output = T> + Zero,
{
    pub fn build(sides: [T; 3]) -> Option<Triangle<T>> {
        if sides.iter().all(|&side| side > T::zero()) {
            let [a, b, c] = sides;
            if a + b >= c && b + c >= a && a + c >= b {
                return Some(Triangle { sides });
            }
        }
        None
    }

    pub fn is_equilateral(&self) -> bool {
        self.sides.iter().all(|&side| side == self.sides[0])
    }

    pub fn is_scalene(&self) -> bool {
        !self.is_isosceles()
    }

    pub fn is_isosceles(&self) -> bool {
        self.sides[0] == self.sides[1]
            || self.sides[1] == self.sides[2]
            || self.sides[0] == self.sides[2]
    }
}

#[cfg(not(feature = "generic"))]
impl Triangle {
    pub fn build(sides: [u64; 3]) -> Option<Triangle> {
        if sides.iter().all(|&side| side > 0) {
            let [a, b, c] = sides;
            if a + b >= c && b + c >= a && a + c >= b {
                return Some(Triangle { sides });
            }
        }
        None
    }

    pub fn is_equilateral(&self) -> bool {
        self.sides.iter().all(|&side| side == self.sides[0])
    }

    pub fn is_scalene(&self) -> bool {
        !self.is_isosceles()
    }

    pub fn is_isosceles(&self) -> bool {
        self.sides[0] == self.sides[1]
            || self.sides[1] == self.sides[2]
            || self.sides[0] == self.sides[2]
    }
}

#[cfg(feature = "generic")]
trait Zero: Sized {
    fn zero() -> Self;
}

#[cfg(feature = "generic")]
impl Zero for u8 {
    fn zero() -> u8 {
        0
    }
}

#[cfg(feature = "generic")]
impl Zero for u16 {
    fn zero() -> u16 {
        0
    }
}

#[cfg(feature = "generic")]
impl Zero for u32 {
    fn zero() -> u32 {
        0
    }
}

#[cfg(feature = "generic")]
impl Zero for u64 {
    fn zero() -> u64 {
        0
    }
}

#[cfg(feature = "generic")]
impl Zero for u128 {
    fn zero() -> u128 {
        0
    }
}

#[cfg(feature = "generic")]
impl Zero for i8 {
    fn zero() -> i8 {
        0
    }
}

#[cfg(feature = "generic")]
impl Zero for i16 {
    fn zero() -> i16 {
        0
    }
}

#[cfg(feature = "generic")]
impl Zero for i32 {
    fn zero() -> i32 {
        0
    }
}

#[cfg(feature = "generic")]
impl Zero for i64 {
    fn zero() -> i64 {
        0
    }
}

#[cfg(feature = "generic")]
impl Zero for i128 {
    fn zero() -> i128 {
        0
    }
}

#[cfg(feature = "generic")]
impl Zero for f32 {
    fn zero() -> f32 {
        0.0
    }
}

#[cfg(feature = "generic")]
impl Zero for f64 {
    fn zero() -> f64 {
        0.0
    }
}
```

Cargo.toml requires no changes (the `generic` feature is already declared).