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
