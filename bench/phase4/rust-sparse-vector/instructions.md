# Sparse vector

Implement `Sparse<T>`, a vector of a given length that stores only its non-zero entries, for any number type `T` with
`T: Copy + Default + PartialEq + Add<Output = T> + Sub<Output = T> + Mul<Output = T>` (`T::default()` is zero; it works
with `i32`, `i64`, `f64`, …).

- `Sparse::new(len)`, `.len()`, `.nnz()` (number of stored entries), `.get(i) -> T` (zero when not stored; panics with
  `index out of range` if `i >= len`), `.set(i, x)` (same panic; setting zero removes the entry, so `nnz` stays exact).
- `Sparse::from_dense(&[T])` and `.to_dense() -> Vec<T>`.
- `&a + &b`, `&a - &b` (panic with `length mismatch` if the lengths differ; entries that become zero are not stored),
  `&a * k` (scale by a scalar `T`; scaling by zero gives an empty vector), and `-&a` when `T: Neg<Output = T>`.
- `.dot(&b) -> T` (same length check) visiting only entries stored in both.
- `.iter()` yields `(index, value)` of the stored entries in increasing index order.
- `Sparse<T>` is `Clone`, `Debug` and `==` (same length and same entries).
- `{}` prints the dense form like `[0, 3, 0, 1]` (using `T: Display`).
