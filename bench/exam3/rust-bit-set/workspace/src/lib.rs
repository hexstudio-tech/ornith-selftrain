/// A set of usize values, one bit each.
#[derive(Default, Clone)]
pub struct BitSet {
    words: Vec<u64>,
}

impl BitSet {
    pub fn new() -> Self {
        todo!()
    }

    pub fn insert(&mut self, value: usize) -> bool {
        todo!("{value}")
    }

    pub fn remove(&mut self, value: usize) -> bool {
        todo!("{value}")
    }

    pub fn contains(&self, value: usize) -> bool {
        todo!("{value}")
    }

    pub fn len(&self) -> usize {
        todo!()
    }

    pub fn is_empty(&self) -> bool {
        todo!()
    }

    pub fn min(&self) -> Option<usize> {
        todo!()
    }

    pub fn max(&self) -> Option<usize> {
        todo!()
    }

    pub fn is_subset(&self, other: &BitSet) -> bool {
        todo!()
    }
}
