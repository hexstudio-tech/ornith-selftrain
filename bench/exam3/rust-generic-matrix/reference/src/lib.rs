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
    pub fn from_rows(rows: Vec<Vec<T>>) -> Result<Self, MatrixError> {
        let cols = rows.first().map_or(0, |r| r.len());
        if cols == 0 {
            return Err(MatrixError::Empty);
        }
        if let Some(i) = rows.iter().position(|r| r.len() != cols) {
            return Err(MatrixError::Ragged(i));
        }
        Ok(Matrix { rows: rows.len(), cols, data: rows.into_iter().flatten().collect() })
    }

    fn build(rows: usize, cols: usize, f: impl Fn(usize, usize) -> T) -> Self {
        Matrix { rows, cols, data: (0..rows * cols).map(|i| f(i / cols, i % cols)).collect() }
    }

    pub fn identity(n: usize) -> Self {
        Self::build(n, n, |r, c| T::from((r == c) as u8))
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    pub fn cols(&self) -> usize {
        self.cols
    }

    pub fn get(&self, r: usize, c: usize) -> Option<&T> {
        (r < self.rows && c < self.cols).then(|| &self.data[r * self.cols + c])
    }

    pub fn row(&self, r: usize) -> &[T] {
        &self.data[r * self.cols..(r + 1) * self.cols]
    }

    pub fn col(&self, c: usize) -> impl Iterator<Item = &T> + '_ {
        assert!(c < self.cols);
        self.data.iter().skip(c).step_by(self.cols)
    }

    pub fn transpose(&self) -> Self {
        Self::build(self.cols, self.rows, |r, c| self[(c, r)])
    }

    pub fn scale(&self, k: T) -> Self {
        Self::build(self.rows, self.cols, |r, c| self[(r, c)] * k)
    }

    pub fn try_add(&self, o: &Self) -> Result<Self, MatrixError> {
        if (self.rows, self.cols) != (o.rows, o.cols) {
            return Err(MatrixError::Shape);
        }
        Ok(Self::build(self.rows, self.cols, |r, c| self[(r, c)] + o[(r, c)]))
    }

    pub fn try_mul(&self, o: &Self) -> Result<Self, MatrixError> {
        if self.cols != o.rows {
            return Err(MatrixError::Shape);
        }
        Ok(Self::build(self.rows, o.cols, |r, c| {
            (1..self.cols).fold(self[(r, 0)] * o[(0, c)], |acc, k| acc + self[(r, k)] * o[(k, c)])
        }))
    }

    pub fn pow(&self, mut n: u32) -> Result<Self, MatrixError> {
        if self.rows != self.cols {
            return Err(MatrixError::NotSquare);
        }
        let (mut result, mut base) = (Self::identity(self.rows), self.clone());
        while n > 0 {
            if n & 1 == 1 {
                result = result.try_mul(&base)?;
            }
            n >>= 1;
            if n > 0 {
                base = base.try_mul(&base)?;
            }
        }
        Ok(result)
    }
}

impl<T> Index<(usize, usize)> for Matrix<T> {
    type Output = T;
    fn index(&self, (r, c): (usize, usize)) -> &T {
        assert!(r < self.rows && c < self.cols, "({r}, {c}) is outside the matrix");
        &self.data[r * self.cols + c]
    }
}

impl<T> IndexMut<(usize, usize)> for Matrix<T> {
    fn index_mut(&mut self, (r, c): (usize, usize)) -> &mut T {
        assert!(r < self.rows && c < self.cols, "({r}, {c}) is outside the matrix");
        &mut self.data[r * self.cols + c]
    }
}

impl<T: fmt::Display> fmt::Display for Matrix<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let cells: Vec<String> = self.data.iter().map(|v| v.to_string()).collect();
        let widths: Vec<usize> =
            (0..self.cols).map(|c| (0..self.rows).map(|r| cells[r * self.cols + c].chars().count()).max().unwrap()).collect();
        for r in 0..self.rows {
            if r > 0 {
                writeln!(f)?;
            }
            let line: Vec<String> = (0..self.cols).map(|c| format!("{:>w$}", cells[r * self.cols + c], w = widths[c])).collect();
            write!(f, "{}", line.join(" "))?;
        }
        Ok(())
    }
}
