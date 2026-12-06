use std::collections::BTreeMap;
use std::fmt;
use std::ops::{Add, Mul, Neg, Sub};

#[derive(Debug, Clone, PartialEq)]
pub struct Sparse<T> {
    len: usize,
    entries: BTreeMap<usize, T>,
}
