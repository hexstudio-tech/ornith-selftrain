Looking at this task, I need to implement a `BitSet` with bit manipulation, iteration, operators, and formatting.

Key design decisions:
- Store bits in `Vec<u64>`: value `n` → bit `n & 63` in word `n >> 6`
- Never shrink memory (only grow on insert)
- Implement `PartialEq`/`Eq` by comparing values (not raw words) so sets with same values are equal regardless of history
- Implement assign operators directly for `&BitSet` so `a |= &b` works
- Trim trailing zero words in operator results for cleanliness

src/lib.rs
```rust
use std::fmt;
use std::ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign, Sub, SubAssign, Xor, XorAssign};

/// A set of usize values, one bit each.
#[derive(Default, Clone, Eq)]
pub struct BitSet {
    words: Vec<u64>,
}

impl BitSet {
    pub fn new() -> Self {
        BitSet { words: Vec::new() }
    }

    pub fn insert(&mut self, value: usize) -> bool {
        let word_index = value >> 6;
        let bit = 1u64 << (value & 63);
        if word_index >= self.words.len() {
            self.words.resize(word_index + 1, 0);
        }
        let was_present = self.words[word_index] & bit != 0;
        self.words[word_index] |= bit;
        !was_present
    }

    pub fn remove(&mut self, value: usize) -> bool {
        let word_index = value >> 6;
        let bit = 1u64 << (value & 63);
        match self.words.get_mut(word_index) {
            Some(word) => {
                let was_present = *word & bit != 0;
                *word &= !bit;
                was_present
            }
            None => false,
        }
    }

    pub fn contains(&self, value: usize) -> bool {
        let word_index = value >> 6;
        let bit = 1u64 << (value & 63);
        self.words
            .get(word_index)
            .map_or(false, |&w| w & bit != 0)
    }

    pub fn len(&self) -> usize {
        self.words.iter().map(|&w| w.count_ones() as usize).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.words.iter().all(|&w| w == 0)
    }

    pub fn min(&self) -> Option<usize> {
        for (i, &w) in self.words.iter().enumerate() {
            if w != 0 {
                return Some((i << 6) + w.trailing_zeros() as usize);
            }
        }
        None
    }

    pub fn max(&self) -> Option<usize> {
        for (i, &w) in self.words.iter().enumerate().rev() {
            if w != 0 {
                let bit = 63 - w.leading_zeros() as usize;
                return Some((i << 6) + bit);
            }
        }
        None
    }

    pub fn is_subset(&self, other: &BitSet) -> bool {
        for (i, &w) in self.words.iter().enumerate() {
            if w == 0 {
                continue;
            }
            let other_word = other.words.get(i).copied().unwrap_or(0);
            if w & !other_word != 0 {
                return false;
            }
        }
        true
    }

    pub fn iter(&self) -> Iter<'_> {
        Iter { set: self, word_index: 0 }
    }

    fn trim(&mut self) {
        while self.words.last().map_or(false, |&w| w == 0) {
            self.words.pop();
        }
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
        for (i, &n) in self.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{n}")?;
        }
        write!(f, "}}")
    }
}

pub struct Iter<'a> {
    set: &'a BitSet,
    word_index: usize,
}

impl<'a> Iterator for Iter<'a> {
    type Item = usize;

    fn next(&mut self) -> Option<usize> {
        loop {
            let w = *self.set.words.get(self.word_index)?;
            self.word_index += 1;
            if w != 0 {
                let bit = w.trailing_zeros() as usize;
                return Some(((self.word_index - 1) << 6) | bit);
            }
        }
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
    fn from_iter<T: IntoIterator<Item = usize>>(iter: T) -> Self {
        let mut set = BitSet::new();
        set.extend(iter);
        set
    }
}

impl Extend<usize> for BitSet {
    fn extend<T: IntoIterator<Item = usize>>(&mut self, iter: T) {
        for v in iter {
            self.insert(v);
        }
    }
}

impl BitOr for &BitSet {
    type Output = BitSet;
    fn bitor(self, rhs: &BitSet) -> BitSet {
        let mut result = BitSet {
            words: vec![0; self.words.len().max(rhs.words.len())],
        };
        for i in 0..result.words.len() {
            let a = self.words.get(i).copied().unwrap_or(0);
            let b = rhs.words.get(i).copied().unwrap_or(0);
            result.words[i] = a | b;
        }
        result.trim();
        result
    }
}

impl BitAnd for &BitSet {
    type Output = BitSet;
    fn bitand(self, rhs: &BitSet) -> BitSet {
        let len = self.words.len().min(rhs.words.len());
        let mut result = BitSet { words: vec![0; len] };
        for i in 0..len {
            result.words[i] = self.words[i] & rhs.words[i];
        }
        result.trim();
        result
    }
}

impl Sub for &BitSet {
    type Output = BitSet;
    fn sub(self, rhs: &BitSet) -> BitSet {
        let mut result = BitSet {
            words: vec![0; self.words.len()],
        };
        for i in 0..result.words.len() {
            let r = rhs.words.get(i).copied().unwrap_or(0);
            result.words[i] = self.words[i] & !r;
        }
        result.trim();
        result
    }
}

impl Xor for &BitSet {
    type Output = BitSet;
    fn xor(self, rhs: &BitSet) -> BitSet {
        let mut result = BitSet {
            words: vec![0; self.words.len().max(rhs.words.len())],
        };
        for i in 0..result.words.len() {
            let a = self.words.get(i).copied().unwrap_or(0);
            let b = rhs.words.get(i).copied().unwrap_or(0);
            result.words[i] = a ^ b;
        }
        result.trim();
        result
    }
}

impl BitOrAssign<&BitSet> for BitSet {
    fn bitor_assign(&mut self, rhs: &BitSet) {
        let len = self.words.len().max(rhs.words.len());
        self.words.resize(len, 0);
        for i in 0..rhs.words.len() {
            self.words[i] |= rhs.words[i];
        }
        self.trim();
    }
}

impl BitAndAssign<&BitSet> for BitSet {
    fn bitand_assign(&mut self, rhs: &BitSet) {
        let len = self.words.len().min(rhs.words.len());
        self.words.truncate(len);
        for i in 0..len {
            self.words[i] &= rhs.words[i];
        }
        self.trim();
    }
}

impl SubAssign<&BitSet> for BitSet {
    fn sub_assign(&mut self, rhs: &BitSet) {
        for (i, &r) in rhs.words.iter().enumerate() {
            if let Some(word) = self.words.get_mut(i) {
                *word &= !r;
            }
        }
        self.trim();
    }
}

impl XorAssign<&BitSet> for BitSet {
    fn xor_assign(&mut self, rhs: &BitSet) {
        let len = self.words.len().max(rhs.words.len());
        self.words.resize(len, 0);
        for i in 0..rhs.words.len() {
            self.words[i] ^= rhs.words[i];
        }
        self.trim();
    }
}
```