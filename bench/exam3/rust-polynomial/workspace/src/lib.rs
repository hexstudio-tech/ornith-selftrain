/// A polynomial in x with integer coefficients.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Poly {}

impl Poly {
    pub fn new(coefficients: &[i64]) -> Self {
        todo!("c0 + c1 x + c2 x^2 ... from {coefficients:?}")
    }

    pub fn term(coefficient: i64, exponent: u32) -> Self {
        todo!("{coefficient} x^{exponent}")
    }

    pub fn coeff(&self, exponent: u32) -> i64 {
        todo!()
    }

    pub fn degree(&self) -> Option<u32> {
        todo!()
    }

    pub fn eval(&self, x: i64) -> i64 {
        todo!()
    }

    pub fn derivative(&self) -> Poly {
        todo!()
    }
}
