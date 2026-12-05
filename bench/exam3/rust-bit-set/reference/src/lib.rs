use std::fmt;
use std::ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign, BitXor, BitXorAssign, Sub, SubAssign};

/// A set of usize values, one bit each.
#[derive(Default, Clone)]
pub struct BitSet {
    words: Vec<u64>,
}

impl BitSet {
    pub fn new() -> Self {
        Self::default()
    }

    fn trim(&mut self) {
        while self.words.last() == Some(&0) {
            self.words.pop();
        }
    }

    pub fn insert(&mut self, value: usize) -> bool {
        let (w, b) = (value / 64, value % 64);
        if w >= self.words.len() {
            self.words.resize(w + 1, 0);
        }
        let new = self.words[w] & (1 << b) == 0;
        self.words[w] |= 1 << b;
        new
    }

    pub fn remove(&mut self, value: usize) -> bool {
        let had = self.contains(value);
        if had {
            self.words[value / 64] &= !(1u64 << (value % 64));
            self.trim();
        }
        had
    }

    pub fn contains(&self, value: usize) -> bool {
        self.words.get(value / 64).is_some_and(|w| w & (1 << (value % 64)) != 0)
    }

    pub fn len(&self) -> usize {
        self.words.iter().map(|w| w.count_ones() as usize).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.words.iter().all(|&w| w == 0)
    }

    pub fn iter(&self) -> impl Iterator<Item = usize> + '_ {
        self.words.iter().enumerate().flat_map(|(i, &w)| (0..64).filter(move |b| w & (1 << b) != 0).map(move |b| i * 64 + b))
    }

    pub fn min(&self) -> Option<usize> {
        self.iter().next()
    }

    pub fn max(&self) -> Option<usize> {
        self.iter().last()
    }

    pub fn is_subset(&self, other: &BitSet) -> bool {
        self.words.iter().enumerate().all(|(i, &w)| w & !other.words.get(i).copied().unwrap_or(0) == 0)
    }

    fn zip(&self, other: &BitSet, f: impl Fn(u64, u64) -> u64) -> BitSet {
        let n = self.words.len().max(other.words.len());
        let get = |v: &Vec<u64>, i: usize| v.get(i).copied().unwrap_or(0);
        let mut s = BitSet { words: (0..n).map(|i| f(get(&self.words, i), get(&other.words, i))).collect() };
        s.trim();
        s
    }
}

impl PartialEq for BitSet {
    fn eq(&self, other: &Self) -> bool {
        self.zip(other, |a, b| a ^ b).is_empty()
    }
}

impl Eq for BitSet {}

impl fmt::Debug for BitSet {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_set().entries(self.iter()).finish()
    }
}

impl FromIterator<usize> for BitSet {
    fn from_iter<I: IntoIterator<Item = usize>>(iter: I) -> Self {
        let mut s = BitSet::new();
        s.extend(iter);
        s
    }
}

impl Extend<usize> for BitSet {
    fn extend<I: IntoIterator<Item = usize>>(&mut self, iter: I) {
        for v in iter {
            self.insert(v);
        }
    }
}

impl<'a> IntoIterator for &'a BitSet {
    type Item = usize;
    type IntoIter = Box<dyn Iterator<Item = usize> + 'a>;
    fn into_iter(self) -> Self::IntoIter {
        Box::new(self.iter())
    }
}

macro_rules! ops {
    ($($t:ident $f:ident $ta:ident $fa:ident $e:expr;)*) => {$(
        impl $t for &BitSet {
            type Output = BitSet;
            fn $f(self, o: &BitSet) -> BitSet { self.zip(o, $e) }
        }
        impl $ta<&BitSet> for BitSet {
            fn $fa(&mut self, o: &BitSet) { *self = self.zip(o, $e) }
        }
    )*};
}
ops! {
    BitOr bitor BitOrAssign bitor_assign |a, b| a | b;
    BitAnd bitand BitAndAssign bitand_assign |a, b| a & b;
    Sub sub SubAssign sub_assign |a, b| a & !b;
    BitXor bitxor BitXorAssign bitxor_assign |a, b| a ^ b;
}
