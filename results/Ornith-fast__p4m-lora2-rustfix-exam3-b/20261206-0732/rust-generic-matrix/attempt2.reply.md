The failing test `reading_outside_panics` expects a panic when reading outside the matrix bounds. My `Index` implementation only validated the *flat* index, so a read like `m[(0, 2)]` on a 2×2 matrix computes `0*2+2 = 2`, which is within the data buffer — returning a wrong element instead of panicking. Similarly, `.col(c)` with `c >= cols` can produce a valid flat index. I need explicit row/column bounds checks.

src/lib.rs
```rust
use std::fmt;
use std::ops::{Add, Index, IndexMut, Mul};

#[derive(Debug, Clone, PartialEq)]
pub struct Matrix<T> {
    rows: usize,
    cols: usize,
    data: Vec<T>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatrixError {
    Empty,
    Ragged(usize),
    Shape,
    NotSquare,
}

impl<T> Matrix<T>
where
    T: Copy + Add<Output = T> + Mul<Output = T> + From<u8>,
{
    pub fn from_rows(rows: Vec<Vec<T>>) -> Result<Matrix<T>, MatrixError> {
        if rows.is_empty() {
            return Err(MatrixError::Empty);
        }
        let cols = rows[0].len();
        if cols == 0 {
            return Err(MatrixError::Empty);
        }
        for (i, row) in rows.iter().enumerate() {
            if row.len() != cols {
                return Err(MatrixError::Ragged(i));
            }
        }
        let mut data = Vec::with_capacity(rows.len() * cols);
        for row in &rows {
            data.extend_from_slice(row);
        }
        Ok(Matrix {
            rows: rows.len(),
            cols,
            data,
        })
    }

    pub fn identity(n: usize) -> Matrix<T> {
        assert!(n > 0, "identity requires n > 0");
        let mut data = vec![T::from(0u8); n * n];
        for i in 0..n {
            data[i * n + i] = T::from(1u8);
        }
        Matrix {
            rows: n,
            cols: n,
            data,
        }
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    pub fn cols(&self) -> usize {
        self.cols
    }

    pub fn get(&self, r: usize, c: usize) -> Option<&T> {
        if r < self.rows && c < self.cols {
            Some(&self.data[r * self.cols + c])
        } else {
            None
        }
    }

    pub fn row(&self, r: usize) -> &[T] {
        &self.data[r * self.cols..(r + 1) * self.cols]
    }

    pub fn col(&self, c: usize) -> impl Iterator<Item = &T> {
        assert!(
            c < self.cols,
            "col index {} is out of bounds for matrix with {} cols",
            c,
            self.cols
        );
        let cols = self.cols;
        let data = &self.data;
        (0..self.rows).map(move |r| &data[r * cols + c])
    }

    pub fn transpose(&self) -> Matrix<T> {
        let mut data = Vec::with_capacity(self.rows * self.cols);
        for c in 0..self.cols {
            for r in 0..self.rows {
                data.push(self.data[r * self.cols + c]);
            }
        }
        Matrix {
            rows: self.cols,
            cols: self.rows,
            data,
        }
    }

    pub fn scale(&self, k: T) -> Matrix<T> {
        Matrix {
            rows: self.rows,
            cols: self.cols,
            data: self.data.iter().map(|x| *x * k).collect(),
        }
    }

    pub fn try_add(&self, other: &Matrix<T>) -> Result<Matrix<T>, MatrixError> {
        if self.rows != other.rows || self.cols != other.cols {
            return Err(MatrixError::Shape);
        }
        let data = self
            .data
            .iter()
            .zip(other.data.iter())
            .map(|(a, b)| *a + *b)
            .collect();
        Ok(Matrix {
            rows: self.rows,
            cols: self.cols,
            data,
        })
    }

    pub fn try_mul(&self, other: &Matrix<T>) -> Result<Matrix<T>, MatrixError> {
        if self.cols != other.rows {
            return Err(MatrixError::Shape);
        }
        let mut data = vec![T::from(0u8); self.rows * other.cols];
        for r in 0..self.rows {
            for c in 0..other.cols {
                let mut sum = T::from(0u8);
                for k in 0..self.cols {
                    sum = sum + self.data[r * self.cols + k] * other.data[k * other.cols + c];
                }
                data[r * other.cols + c] = sum;
            }
        }
        Ok(Matrix {
            rows: self.rows,
            cols: other.cols,
            data,
        })
    }

    pub fn pow(&self, n: usize) -> Result<Matrix<T>, MatrixError> {
        if self.rows != self.cols {
            return Err(MatrixError::NotSquare);
        }
        let mut result = Matrix::identity(self.rows);
        let mut base = self.clone();
        let mut exp = n;
        while exp > 0 {
            if exp & 1 == 1 {
                result = result.try_mul(&base)?;
            }
            exp >>= 1;
            if exp > 0 {
                base = base.try_mul(&base)?;
            }
        }
        Ok(result)
    }
}

impl<T> Index<(usize, usize)> for Matrix<T> {
    type Output = T;
    fn index(&self, index: (usize, usize)) -> &Self::Output {
        let (r, c) = index;
        assert!(
            r < self.rows && c < self.cols,
            "index ({}, {}) is out of bounds for {}x{} matrix",
            r,
            c,
            self.rows,
            self.cols
        );
        &self.data[r * self.cols + c]
    }
}

impl<T> IndexMut<(usize, usize)> for Matrix<T> {
    fn index_mut(&mut self, index: (usize, usize)) -> &mut Self::Output {
        let (r, c) = index;
        assert!(
            r < self.rows && c < self.cols,
            "index ({}, {}) is out of bounds for {}x{} matrix",
            r,
            c,
            self.rows,
            self.cols
        );
        &mut self.data[r * self.cols + c]
    }
}

impl<T> fmt::Display for Matrix<T>
where
    T: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut widths = vec![0usize; self.cols];
        for r in 0..self.rows {
            for c in 0..self.cols {
                let s = self.data[r * self.cols + c].to_string();
                widths[c] = widths[c].max(s.len());
            }
        }
        let mut lines = Vec::with_capacity(self.rows);
        for r in 0..self.rows {
            let mut parts = Vec::with_capacity(self.cols);
            for c in 0..self.cols {
                let s = self.data[r * self.cols + c].to_string();
                parts.push(format!("{:>width$}", s, width = widths[c]));
            }
            lines.push(parts.join(" "));
        }
        write!(f, "{}", lines.join("\n"))
    }
}
```