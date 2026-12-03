# Interval set

Implement `IntervalSet`, a set of `i64` numbers stored as half-open ranges `[start, end)`.

- `from_ranges(&[(start, end)])` builds the set. Ranges may come in any order and overlap. A range with `start >= end`
  is empty and is ignored.
- `ranges()` returns the ranges sorted, with overlapping **and touching** ranges merged: `[1, 3)` and `[3, 5)` become
  `[1, 5)`.
- `contains(x)` tells whether `x` is in the set.
- `count()` returns how many numbers the set contains. It must be right for every set of `i64` ranges, including
  `[i64::MIN, i64::MAX)`.

The type must also support:

- the operators `|` (union), `&` (intersection) and `-` (difference) between two **references**: `&a | &b`. The operands
  stay usable and the result is an `IntervalSet`;
- `IntervalSet::default()` (the empty set), cloning, `==` (same numbers), and printing with `{:?}`;
- collecting from an iterator of `(i64, i64)`: `iter.collect::<IntervalSet>()`;
- printing with `{}`: `{[1, 4), [6, 9)}`, and `{}` for the empty set.
