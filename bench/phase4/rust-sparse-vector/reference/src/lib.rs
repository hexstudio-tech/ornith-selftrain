use std::collections::BTreeMap;
use std::fmt;
use std::ops::{Add, Mul, Neg, Sub};

#[derive(Debug, Clone, PartialEq)]
pub struct Sparse<T> {
    len: usize,
    entries: BTreeMap<usize, T>,
}

pub trait Num: Copy + Default + PartialEq + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> {}
impl<T: Copy + Default + PartialEq + Add<Output = T> + Sub<Output = T> + Mul<Output = T>> Num for T {}

impl<T: Num> Sparse<T> {
    pub fn new(len: usize) -> Self {
        Sparse { len, entries: BTreeMap::new() }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn nnz(&self) -> usize {
        self.entries.len()
    }

    pub fn get(&self, i: usize) -> T {
        assert!(i < self.len, "index out of range");
        self.entries.get(&i).copied().unwrap_or_default()
    }

    pub fn set(&mut self, i: usize, x: T) {
        assert!(i < self.len, "index out of range");
        if x == T::default() {
            self.entries.remove(&i);
        } else {
            self.entries.insert(i, x);
        }
    }

    pub fn from_dense(v: &[T]) -> Self {
        let mut s = Sparse::new(v.len());
        for (i, x) in v.iter().enumerate() {
            s.set(i, *x);
        }
        s
    }

    pub fn to_dense(&self) -> Vec<T> {
        (0..self.len).map(|i| self.get(i)).collect()
    }

    pub fn iter(&self) -> impl Iterator<Item = (usize, T)> + '_ {
        self.entries.iter().map(|(i, x)| (*i, *x))
    }

    pub fn dot(&self, o: &Sparse<T>) -> T {
        assert_eq!(self.len, o.len, "length mismatch");
        self.entries.iter().filter_map(|(i, x)| o.entries.get(i).map(|y| *x * *y)).fold(T::default(), |a, b| a + b)
    }

    fn zip(&self, o: &Sparse<T>, f: impl Fn(T, T) -> T) -> Sparse<T> {
        assert!(self.len == o.len, "length mismatch");
        let mut s = Sparse::new(self.len);
        for i in self.entries.keys().chain(o.entries.keys()) {
            s.set(*i, f(self.get(*i), o.get(*i)));
        }
        s
    }
}

impl<T: Num> Add for &Sparse<T> {
    type Output = Sparse<T>;
    fn add(self, o: &Sparse<T>) -> Sparse<T> {
        self.zip(o, |a, b| a + b)
    }
}

impl<T: Num> Sub for &Sparse<T> {
    type Output = Sparse<T>;
    fn sub(self, o: &Sparse<T>) -> Sparse<T> {
        self.zip(o, |a, b| a - b)
    }
}

impl<T: Num> Mul<T> for &Sparse<T> {
    type Output = Sparse<T>;
    fn mul(self, k: T) -> Sparse<T> {
        let mut s = Sparse::new(self.len);
        for (i, x) in self.iter() {
            s.set(i, x * k);
        }
        s
    }
}

impl<T: Num + Neg<Output = T>> Neg for &Sparse<T> {
    type Output = Sparse<T>;
    fn neg(self) -> Sparse<T> {
        let mut s = Sparse::new(self.len);
        for (i, x) in self.iter() {
            s.set(i, -x);
        }
        s
    }
}

impl<T: Num + fmt::Display> fmt::Display for Sparse<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("[")?;
        for i in 0..self.len {
            if i > 0 {
                f.write_str(", ")?;
            }
            write!(f, "{}", self.get(i))?;
        }
        f.write_str("]")
    }
}
