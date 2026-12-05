# Generic matrix

Implement `Matrix<T>`, a matrix of numbers of any type `T` that is `Copy`, can be added and multiplied with itself, and
can be built from a `u8` (`T: From<u8>`, which gives 0 and 1). `i32`, `i64` and `f64` all work.

- `Matrix::from_rows(rows: Vec<Vec<T>>) -> Result<Matrix<T>, MatrixError>`: `MatrixError::Empty` if there are no rows or
  the first row is empty, `MatrixError::Ragged(i)` if row `i` (counting from 0) is not as long as the first one;
- `Matrix::identity(n)` (for `n > 0`);
- `.rows()`, `.cols()`, `m[(r, c)]` to read and to write, `.get(r, c) -> Option<&T>`;
- `.row(r) -> &[T]` and `.col(c)`, an iterator of `&T` from top to bottom;
- `.transpose()`, `.scale(k)`;
- `.try_add(&other)` and `.try_mul(&other)` return `Err(MatrixError::Shape)` when the sizes do not fit (the usual matrix
  rules); `.pow(n)` multiplies a square matrix by itself (`pow(0)` is the identity) and returns `Err(MatrixError::NotSquare)`
  otherwise. Neither changes the operands;
- matrices are `Clone`, `Debug` and comparable with `==`;
- `{}` prints one line per row (without a final line break); in each column the values are right-aligned to the widest
  value of that column, and columns are separated by one space.
