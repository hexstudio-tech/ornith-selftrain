use generic_matrix::{Matrix, MatrixError as E};

fn m(rows: &[&[i64]]) -> Matrix<i64> {
    Matrix::from_rows(rows.iter().map(|r| r.to_vec()).collect()).unwrap()
}

#[test]
fn building_and_reading() {
    let a = m(&[&[1, 2, 3], &[4, 5, 6]]);
    assert_eq!((a.rows(), a.cols()), (2, 3));
    assert_eq!(a[(1, 2)], 6);
    assert_eq!(a.get(0, 1), Some(&2));
    assert_eq!(a.get(2, 0), None);
    assert_eq!(a.get(0, 3), None);
    assert_eq!(a.row(1), [4, 5, 6]);
    assert_eq!(a.col(1).copied().collect::<Vec<_>>(), [2, 5]);
    assert_eq!(Matrix::<i32>::identity(2), Matrix::from_rows(vec![vec![1, 0], vec![0, 1]]).unwrap());
}

#[test]
fn bad_shapes() {
    assert_eq!(Matrix::<i64>::from_rows(vec![]), Err(E::Empty));
    assert_eq!(Matrix::<i64>::from_rows(vec![vec![]]), Err(E::Empty));
    assert_eq!(Matrix::<i64>::from_rows(vec![vec![], vec![1]]), Err(E::Empty));
    assert_eq!(Matrix::from_rows(vec![vec![1, 2], vec![3, 4], vec![5]]), Err(E::Ragged(2)));
    assert_eq!(Matrix::from_rows(vec![vec![1], vec![2, 3], vec![]]), Err(E::Ragged(1)));
}

#[test]
fn writing_through_the_index() {
    let mut a = m(&[&[1, 2], &[3, 4]]);
    a[(0, 1)] = 9;
    a[(1, 0)] += 10;
    assert_eq!(a, m(&[&[1, 9], &[13, 4]]));
}

#[test]
#[should_panic]
fn reading_outside_panics() {
    let a = m(&[&[1, 2], &[3, 4]]);
    let _ = a[(0, 2)];
}

#[test]
fn transpose_and_scale() {
    let a = m(&[&[1, 2, 3], &[4, 5, 6]]);
    assert_eq!(a.transpose(), m(&[&[1, 4], &[2, 5], &[3, 6]]));
    assert_eq!(a.transpose().transpose(), a);
    assert_eq!(a.scale(-2), m(&[&[-2, -4, -6], &[-8, -10, -12]]));
}

#[test]
fn adding_and_multiplying() {
    let a = m(&[&[1, 2, 3], &[4, 5, 6]]);
    let b = m(&[&[7, 8], &[9, 10], &[11, 12]]);
    assert_eq!(a.try_mul(&b), Ok(m(&[&[58, 64], &[139, 154]])));
    assert_eq!(b.try_mul(&a), Ok(m(&[&[39, 54, 69], &[49, 68, 87], &[59, 82, 105]])));
    assert_eq!(a.try_mul(&a), Err(E::Shape));
    assert_eq!(a.try_add(&a), Ok(a.scale(2)));
    assert_eq!(a.try_add(&b), Err(E::Shape));
    assert_eq!(m(&[&[1, 2, 3]]).try_mul(&m(&[&[4], &[5], &[6]])), Ok(m(&[&[32]])));
    assert_eq!(a, m(&[&[1, 2, 3], &[4, 5, 6]]));
}

#[test]
fn powers() {
    let fib = m(&[&[1, 1], &[1, 0]]);
    assert_eq!(fib.pow(0), Ok(Matrix::identity(2)));
    assert_eq!(fib.pow(1), Ok(fib.clone()));
    assert_eq!(fib.pow(10).unwrap()[(0, 1)], 55);
    assert_eq!(fib.pow(90).unwrap()[(0, 1)], 2_880_067_194_370_816_120);
    assert_eq!(m(&[&[1, 2, 3]]).pow(2), Err(E::NotSquare));
    assert_eq!(m(&[&[1, 2, 3]]).pow(0), Err(E::NotSquare));
}

#[test]
fn other_number_types() {
    let f = Matrix::from_rows(vec![vec![0.5, 1.0], vec![2.0, 4.0]]).unwrap();
    assert_eq!(f.scale(2.0), Matrix::from_rows(vec![vec![1.0, 2.0], vec![4.0, 8.0]]).unwrap());
    assert_eq!(f.try_mul(&Matrix::identity(2)), Ok(f.clone()));
    let small: Matrix<i32> = Matrix::identity(3).scale(7);
    assert_eq!(small.col(2).sum::<i32>(), 7);
}

#[test]
fn display_aligns_columns() {
    let a = m(&[&[1, -20, 3], &[400, 5, 6]]);
    assert_eq!(a.to_string(), "  1 -20 3\n400   5 6");
    assert_eq!(m(&[&[7]]).to_string(), "7");
    let f = Matrix::from_rows(vec![vec![1.5], vec![10.0]]).unwrap();
    assert_eq!(f.to_string(), "1.5\n 10");
}
