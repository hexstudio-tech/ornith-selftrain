# Task

# Bit set

Implement `BitSet`, a set of `usize` values stored as bits in a vector of `u64` words. Memory grows only up to the largest
value ever inserted.

- `BitSet::new()` (also `Default`), `.insert(n) -> bool` (true if `n` was not there), `.remove(n) -> bool` (true if it was
  there), `.contains(n)`, `.len()` (number of values), `.is_empty()`, `.min()` and `.max()` (`Option<usize>`);
- `.iter()` yields the values in increasing order; `for n in &set` does the same;
- `.is_subset(&other)`;
- `BitSet` can be built with `collect()` from values and grown with `.extend(values)`;
- `&a | &b`, `&a & &b`, `&a - &b` (values of `a` not in `b`) and `&a ^ &b` give a new set; `a |= &b`, `a &= &b`, `a -= &b`
  and `a ^= &b` change `a`;
- sets are `Clone` and equal (`==`) when they have the same values, whatever was inserted and removed before;
- `{:?}` prints the values like a list in braces: `{1, 5, 64}`, and `{}` when empty.


# Editable files

src/lib.rs
```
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
```


# Read-only files (for reference, do not edit)

Cargo.toml
```
[package]
name = "bit-set"
version = "0.1.0"
edition = "2021"
```


Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.