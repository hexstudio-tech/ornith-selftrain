use std::ops::Add;

#[derive(Debug, PartialEq)]
pub struct Triangle<T> {
    sides: [T; 3],
}

impl<T> Triangle<T>
where
    T: Copy + PartialEq + PartialOrd + Add<Output = T>,
{
    pub fn build(sides: [T; 3]) -> Option<Triangle<T>> {
        let [a, b, c] = sides;

        // A valid triangle requires the triangle inequality for all three
        // combinations of sides, and every side must have a strictly
        // positive length. A side `s` is zero exactly when `s + s == s`,
        // which lets us test positivity without needing a `Zero` trait.
        // Any negative side is already excluded by the inequality checks.
        if a + b >= c
            && b + c >= a
            && a + c >= b
            && a != a + a
            && b != b + b
            && c != c + c
        {
            Some(Triangle { sides })
        } else {
            None
        }
    }

    pub fn is_equilateral(&self) -> bool {
        self.sides[0] == self.sides[1] && self.sides[1] == self.sides[2]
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
