pub struct Matrix<T> {
    rows: usize,
    cols: usize,
    data: Vec<T>,
}

pub enum MatrixError {
    Empty,
    Ragged(usize),
    Shape,
    NotSquare,
}
