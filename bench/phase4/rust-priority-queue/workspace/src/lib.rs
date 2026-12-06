use std::cmp::Ordering;
use std::ops::{Deref, DerefMut};

pub struct Heap<T, F> {
    items: Vec<T>,
    cmp: F,
}

pub struct PeekMut<'a, T, F: Fn(&T, &T) -> Ordering> {
    heap: &'a mut Heap<T, F>,
}

impl<T, F: Fn(&T, &T) -> Ordering> Heap<T, F> {
    pub fn with_cmp(cmp: F) -> Self {
        todo!()
    }

    pub fn push(&mut self, item: T) {
        todo!()
    }

    pub fn pop(&mut self) -> Option<T> {
        todo!()
    }
}
