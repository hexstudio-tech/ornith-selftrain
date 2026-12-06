Looking at this task, I need to implement a bitset backed by `Vec<u64>`, where value `n` lives in word `n/64` at bit `n%64`. Key considerations: never shrink on remove (memory grows only to largest inserted), manual `PartialEq` (since removed bits leave gaps), a custom ordered iterator, and all the set operators.

src/lib.rs
```rust
/// A set of usize values, one bit each.
#[derive(Default, Clone)]
pub struct BitSet {
    words: Vec<u64>,
}

impl BitSet {
    pub fn new() -> Self {
        BitSet { words: Vec::new() }
    }

    pub fn insert(&mut self, value: usize) -> bool {
        let word_idx = value / 64;
        let bit = 1u64 << (value % 64);
        if word_idx >= self.words.len() {
            self.words.resize_with(word_idx + 1, || 0);
        }
        let word = &mut self.words[word_idx];
        let was_present = *word & bit != 0;
        *word |= bit;
        !was_present
    }

    pub fn remove(&mut self, value: usize) -> bool {
        let word_idx = value / 64;
        let bit = 1u64 << (value % 64);
        match self.words.get_mut(word_idx) {
            Some(word) => {
                let was_present = *word & bit != 0;
                *word &= !bit;
                was_present
            }
            None => false,
        }
    }

    pub fn contains(&self, value: usize) -> bool {
        match self.words.get(value / 64) {
            Some(word) => *word & (1u64 << (value % 64)) != 0,
            None => false,
        }
    }

    pub fn len(&self) -> usize {
        self.words.iter().map(|w| w.count_ones() as usize).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn min(&self) -> Option<usize> {
        for (word_idx, word) in self.words.iter().enumerate() {
            if *word != 0 {
                return Some(word_idx * 64 + word.trailing_zeros() as usize);
            }
        }
        None
    }

    pub fn max(&self) -> Option<usize> {
        for (offset, word) in self.words.iter().rev().enumerate() {
            if *word != 0 {
                let word_idx = self.words.len() - 1 - offset;
                return Some(word_idx * 64 + (63 - word.leading_zeros()) as usize);
            }
        }
        None
    }

    pub fn is_subset(&self, other: &BitSet) -> bool {
        for (word_idx, word) in self.words.iter().enumerate() {
            match other.words.get(word_idx) {
                Some(other_word) if word & other_word == word => {}
                _ => return false,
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

impl<'a> IntoIterator for &'a BitSet {
    type Item = usize;
    type IntoIter = Iter<'a>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

// Operators

impl BitOr<&BitSet> for &BitSet {
    type Output = BitSet;
    fn bit_or(self, other: &BitSet) -> BitSet {
        let mut result = self.clone();
        result |= other;
        result
    }
}

impl BitOrAssign<&BitSet> for BitSet {
    fn bit_or_assign(&mut self, other: &BitSet) {
        let len = self.words.len().max(other.words.len());
        self.words.resize_with(len, || 0);
        for word in other.words.iter() {
            self.words[self.words.len() - other.words.len()] |= *word;
        }
    }
}

impl BitAnd<&BitSet> for &BitSet {
    type Output = BitSet;
    fn bit_and(self, other: &BitSet) -> BitSet {
        let len = self.words.len().min(other.words.len());
        let mut result = BitSet { words: Vec::with_capacity(len) };
        for i in 0..len {
            result.words.push(self.words[i] & other.words[i]);
        }
        result
    }
}

impl BitAndAssign<&BitSet> for BitSet {
    fn bit_and_assign(&mut self, other: &BitSet) {
        let len = self.words.len().min(other.words.len());
        self.words.truncate(len);
        for i in 0..len {
            self.words[i] &= other.words[i];
        }
    }
}

impl Sub<&BitSet> for &BitSet {
    type Output = BitSet;
    fn sub(self, other: &BitSet) -> BitSet {
        let mut result = self.clone();
        result -= other;
        result
    }
}

impl SubAssign<&BitSet> for BitSet {
    fn sub_assign(&mut self, other: &BitSet) {
        let len = self.words.len().max(other.words.len());
        self.words.resize_with(len, || 0);
        for word in other.words.iter() {
            self.words[self.words.len() - other.words.len()] &= !*word;
        }
    }
}

impl BitXor<&BitSet> for &BitSet {
    type Output = BitSet;
    fn bit_xor(self, other: &BitSet) -> BitSet {
        let len = self.words.len().max(other.words.len());
        let mut result = BitSet { words: Vec::with_capacity(len) };
        for i in 0..len {
            let a = self.words.get(i).copied().unwrap_or(0);
            let b = other.words.get(i).copied().unwrap_or(0);
            result.words.push(a ^ b);
        }
        result
    }
}

impl BitXorAssign<&BitSet> for BitSet {
    fn bit_xor_assign(&mut self, other: &BitSet) {
        let len = self.words.len().max(other.words.len());
        self.words.resize_with(len, || 0);
        for word in other.words.iter() {
            self.words[self.words.len() - other.words.len()] ^= *word;
        }
    }
}

impl std::fmt::Debug for BitSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{")?;
        for (i, n) in self.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{n}")?;
        }
        write!(f, "}")
    }
}

// Iterator

pub struct Iter<'a> {
    words: &'a [u64],
    current_word: usize,
    current_bit: usize,
}

impl<'a> Iter<'a> {
    fn new(words: &'a [u64]) -> Self {
        Iter { words, current_word: 0, current_bit: 0 }
    }
}

impl<'a> Iterator for Iter<'a> {
    type Item = usize;

    fn next(&mut self) -> Option<usize> {
        loop {
            if self.current_word >= self.words.len() {
                return None;
            }
            let word = self.words[self.current_word];
            let bit = 1u64 << self.current_bit;
            if word & bit != 0 {
                let value = self.current_word * 64 + self.current_bit;
                if self.current_bit == 63 {
                    self.current_word += 1;
                    self.current_bit = 0;
                } else {
                    self.current_bit += 1;
                }
                return Some(value);
            }
            if self.current_bit == 63 {
                self.current_word += 1;
                self.current_bit = 0;
            } else {
                self.current_bit += 1;
            }
        }
    }
}
```