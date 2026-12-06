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
    T: Copy + From<u8> + Add<Output = T> + Mul<Output = T>,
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
        let data: Vec<T> = rows.into_iter().flatten().collect();
        Ok(Matrix {
            rows: rows.len(),
            cols,
            data,
        })
    }

    pub fn identity(n: usize) -> Matrix<T> {
        let mut data = vec![T::from(0); n * n];
        for i in 0..n {
            data[i * n + i] = T::from(1);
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
        let start = r * self.cols;
        &self.data[start..start + self.cols]
    }

    pub fn col(&self, c: usize) -> ColIterator<'_, T> {
        ColIterator {
            data: &self.data,
            cols: self.cols,
            rows: self.rows,
            c,
            row: 0,
        }
    }

    pub fn transpose(&self) -> Matrix<T> {
        let mut data = Vec::with_capacity(self.data.len());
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
            .zip(&other.data)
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
        let mut data = vec![T::from(0); self.rows * other.cols];
        for r in 0..self.rows {
            for c in 0..other.cols {
                let mut sum = T::from(0);
                for k in 0..self.cols {
                    sum += self.data[r * self.cols + k] * other.data[k * other.cols + c];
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
        for _ in 0..n {
            result = result.try_mul(self)?;
        }
        Ok(result)
    }
}

impl<T> Index<(usize, usize)> for Matrix<T> {
    type Output = T;
    fn index(&self, index: (usize, usize)) -> &<Self as Index>::Output {
        let (r, c) = index;
        &self.data[r * self.cols + c]
    }
}

impl<T> IndexMut<(usize, usize)> for Matrix<T> {
    fn index_mut(&mut self, index: (usize, usize)) -> &mut <Self as IndexMut>::Output {
        let (r, c) = index;
        &mut self.data[r * self.cols + c]
    }
}

impl<T: fmt::Display> fmt::Display for Matrix<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut lines = Vec::with_capacity(self.rows);
        for r in 0..self.rows {
            let mut cells = Vec::with_capacity(self.cols);
            for c in 0..self.cols {
                cells.push(format!("{}", &self.data[r * self.cols + c]));
            }
            let max_width = cells.iter().map(|s| s.len()).max().unwrap_or(0);
            let line: String = cells
                .iter()
                .map(|s| format!("{:>width$}", s, width = max_width))
                .collect::<Vec<_>>()
                .join(" ");
            lines.push(line);
        }
        write!(f, "{}", lines.join("\n"))
    }
}

pub struct ColIterator<'a, T> {
    data: &'a [T],
    cols: usize,
    rows: usize,
    c: usize,
    row: usize,
}

impl<'a, T> Iterator for ColIterator<'a, T> {
    type Item = &'a T;
    fn next(&mut self) -> Option<Self::Item> {
        if self.row < self.rows {
            let item = &self.data[self.row * self.cols + self.c];
            self.row += 1;
            Some(item)
        } else {
            None
        }
    }
}
```