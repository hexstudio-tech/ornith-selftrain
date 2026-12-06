Looking at this task, I need to implement a `BitSet` with all the specified operations. Let me work through the design carefully.

Key considerations:
- Storage: `usize` value `n` → bit `n & 63` in word `n >> 6`
- Memory grows only on insert, never shrinks
- `==` must compare actual values (not raw words, since removing doesn't shrink)
- Custom iterator for clean `IntoIterator` impl
- All the `std::ops` traits for bitwise operations

Here's my implementation:

src/lib.rs
```rust
/// A set of usize values, one bit each.
#[derive(Clone, Default)]
pub struct BitSet {
    words: Vec<u64>,
}

impl BitSet {
    pub fn new() -> Self {
        BitSet { words: Vec::new() }
    }

    pub fn insert(&mut self, value: usize) -> bool {
        let word_index = value >> 6;
        let bit_index = value & 63;
        if word_index >= self.words.len() {
            self.words.resize_with(word_index + 1, Default::default);
        }
        let word = &mut self.words[word_index];
        let mask = 1u64 << bit_index;
        let was_present = (*word & mask) != 0;
        *word |= mask;
        !was_present
    }

    pub fn remove(&mut self, value: usize) -> bool {
        let word_index = value >> 6;
        let bit_index = value & 63;
        if word_index >= self.words.len() {
            return false;
        }
        let word = &mut self.words[word_index];
        let mask = 1u64 << bit_index;
        let was_present = (*word & mask) != 0;
        *word &= !mask;
        was_present
    }

    pub fn contains(&self, value: usize) -> bool {
        match self.words.get(value >> 6) {
            Some(word) => (*word & (1u64 << (value & 63))) != 0,
            None => false,
        }
    }

    pub fn len(&self) -> usize {
        self.words.iter().map(|w| w.count_ones() as usize).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.words.iter().all(|w| *w == 0)
    }

    pub fn min(&self) -> Option<usize> {
        for (word_index, word) in self.words.iter().enumerate() {
            if *word != 0 {
                return Some((word_index << 6) + word.trailing_zeros() as usize);
            }
        }
        None
    }

    pub fn max(&self) -> Option<usize> {
        for (rev_index, word) in self.words.iter().rev().enumerate() {
            if *word != 0 {
                let word_index = self.words.len() - 1 - rev_index;
                return Some((word_index << 6) + (63 - word.leading_zeros() as usize));
            }
        }
        None
    }

    pub fn is_subset(&self, other: &BitSet) -> bool {
        for (word_index, word) in self.words.iter().enumerate() {
            match other.words.get(word_index) {
                Some(other_word) => {
                    if *word & !*other_word != 0 {
                        return false;
                    }
                }
                None => {
                    if *word != 0 {
                        return false;
                    }
                }
            }
        }
        true
    }

    pub fn iter(&self) -> Iter<'_> {
        Iter::new(&self.words)
    }
}

impl PartialEq for BitSet {
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len() && self.is_subset(other)
    }
}

impl fmt::Debug for BitSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{{")?;
        for (i, &value) in self.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{value}")?;
        }
        write!(f, "}}")
    }
}

impl<'a> IntoIterator for &'a BitSet {
    type Item = usize;
    type IntoIter = Iter<'a>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl FromIterator<usize> for BitSet {
    fn from_iter<I: IntoIterator<Item = usize>>(iter: I) -> Self {
        let mut set = BitSet::new();
        for value in iter {
            set.insert(value);
        }
        set
    }
}

impl Extend<usize> for BitSet {
    fn extend<I: IntoIterator<Item = usize>>(&mut self, iter: I) {
        for value in iter {
            self.insert(value);
        }
    }
}

impl BitOr for &BitSet {
    type Output = BitSet;
    fn bit_or(self, rhs: &BitSet) -> BitSet {
        let len = self.words.len().max(rhs.words.len());
        let mut result = BitSet {
            words: vec![0; len],
        };
        for i in 0..len {
            let a = self.words.get(i).copied().unwrap_or(0);
            let b = rhs.words.get(i).copied().unwrap_or(0);
            result.words[i] = a | b;
        }
        result
    }
}

impl BitAnd for &BitSet {
    type Output = BitSet;
    fn bit_and(self, rhs: &BitSet) -> BitSet {
        let len = self.words.len().min(rhs.words.len());
        let mut result = BitSet {
            words: vec![0; len],
        };
        for i in 0..len {
            result.words[i] = self.words[i] & rhs.words[i];
        }
        result
    }
}

impl Sub for &BitSet {
    type Output = BitSet;
    fn sub(self, rhs: &BitSet) -> BitSet {
        let len = self.words.len();
        let mut result = BitSet {
            words: self.words.clone(),
        };
        for i in 0..len {
            let b = rhs.words.get(i).copied().unwrap_or(0);
            result.words[i] &= !b;
        }
        result
    }
}

impl BitXor for &BitSet {
    type Output = BitSet;
    fn bit_xor(self, rhs: &BitSet) -> BitSet {
        let len = self.words.len().max(rhs.words.len());
        let mut result = BitSet {
            words: vec![0; len],
        };
        for i in 0..len {
            let a = self.words.get(i).copied().unwrap_or(0);
            let b = rhs.words.get(i).copied().unwrap_or(0);
            result.words[i] = a ^ b;
        }
        result
    }
}

impl BitOrAssign for BitSet {
    fn or_assign(&mut self, rhs: BitSet) {
        let len = self.words.len().max(rhs.words.len());
        self.words.resize(len, 0);
        for i in 0..len {
            self.words[i] |= rhs.words[i];
        }
    }
}

impl BitAndAssign for BitSet {
    fn and_assign(&mut self, rhs: BitSet) {
        let len = self.words.len().min(rhs.words.len());
        for i in 0..len {
            self.words[i] &= rhs.words[i];
        }
        for i in len..self.words.len() {
            self.words[i] = 0;
        }
        self.words.truncate(len);
    }
}

impl SubAssign for BitSet {
    fn sub_assign(&mut self, rhs: BitSet) {
        for i in 0..self.words.len() {
            let b = rhs.words.get(i).copied().unwrap_or(0);
            self.words[i] &= !b;
        }
    }
}

impl BitXorAssign for BitSet {
    fn xor_assign(&mut self, rhs: BitSet) {
        let len = self.words.len().max(rhs.words.len());
        self.words.resize(len, 0);
        for i in 0..len {
            self.words[i] ^= rhs.words[i];
        }
    }
}

/// Iterator over the values of a `BitSet` in increasing order.
pub struct Iter<'a> {
    words_iter: std::iter::Enumerate<std::slice::Iter<'a, u64>>,
    word_index: usize,
    word: u64,
}

impl<'a> Iter<'a> {
    fn new(words: &'a [u64]) -> Self {
        Iter {
            words_iter: words.iter().enumerate(),
            word_index: 0,
            word: 0,
        }
    }
}

impl<'a> Iterator for Iter<'a> {
    type Item = usize;

    fn next(&mut self) -> Option<usize> {
        loop {
            if self.word != 0 {
                let bit_index = self.word.trailing_zeros() as usize;
                self.word &= self.word - 1;
                return Some((self.word_index << 6) + bit_index);
            }
            match self.words_iter.next() {
                Some((idx, w)) => {
                    self.word_index = idx;
                    self.word = *w;
                }
                None => return None,
            }
        }
    }
}

use std::fmt;
use std::ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign, BitXor, BitXorAssign, Sub, SubAssign};
```