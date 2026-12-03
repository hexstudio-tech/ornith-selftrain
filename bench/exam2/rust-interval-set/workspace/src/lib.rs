/// A set of `i64` numbers, stored as half-open ranges.
pub struct IntervalSet {}

impl IntervalSet {
    pub fn from_ranges(ranges: &[(i64, i64)]) -> Self {
        todo!("build a set from {ranges:?}")
    }

    pub fn ranges(&self) -> Vec<(i64, i64)> {
        todo!()
    }

    pub fn contains(&self, x: i64) -> bool {
        todo!("is {x} in the set?")
    }

    pub fn count(&self) -> u64 {
        todo!()
    }
}
