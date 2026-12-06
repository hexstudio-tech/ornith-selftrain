use std::fmt;
use std::ops::{Index, IndexMut};

pub struct Ring<T> {
    slots: Vec<Option<T>>,
}

impl<T> Ring<T> {
    pub fn with_capacity(capacity: usize) -> Self {
        todo!("{capacity}")
    }

    pub fn push(&mut self, value: T) -> Option<T> {
        todo!()
    }

    pub fn pop(&mut self) -> Option<T> {
        todo!()
    }
}
