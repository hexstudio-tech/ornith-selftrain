use sparse_vector::Sparse;

#[test]
fn set_get_and_exact_nnz() {
    let mut v: Sparse<i32> = Sparse::new(1000);
    assert_eq!((v.len(), v.nnz(), v.get(999)), (1000, 0, 0));
    v.set(10, 5);
    v.set(500, -2);
    assert_eq!((v.get(10), v.get(500), v.nnz()), (5, -2, 2));
    v.set(10, 0);
    assert_eq!(v.nnz(), 1);
    assert_eq!(v.iter().collect::<Vec<_>>(), vec![(500, -2)]);
}

#[test]
#[should_panic(expected = "index out of range")]
fn get_out_of_range() {
    let v: Sparse<i64> = Sparse::new(3);
    v.get(3);
}

#[test]
#[should_panic(expected = "index out of range")]
fn set_out_of_range() {
    let mut v: Sparse<i64> = Sparse::new(3);
    v.set(7, 1);
}

#[test]
fn dense_round_trip_and_display() {
    let v = Sparse::from_dense(&[0, 3, 0, 1]);
    assert_eq!(v.nnz(), 2);
    assert_eq!(v.to_dense(), vec![0, 3, 0, 1]);
    assert_eq!(v.to_string(), "[0, 3, 0, 1]");
    assert_eq!(Sparse::<f64>::from_dense(&[0.0, 1.5]).to_string(), "[0, 1.5]");
    assert_eq!(Sparse::<i32>::new(0).to_string(), "[]");
}

#[test]
fn arithmetic_drops_zeros() {
    let a = Sparse::from_dense(&[1, 0, 2, 0]);
    let b = Sparse::from_dense(&[-1, 4, 0, 0]);
    let s = &a + &b;
    assert_eq!(s.to_dense(), vec![0, 4, 2, 0]);
    assert_eq!(s.nnz(), 2);
    assert_eq!((&a - &a).nnz(), 0);
    assert_eq!((&a - &b).to_dense(), vec![2, -4, 2, 0]);
    assert_eq!((&a * 3).to_dense(), vec![3, 0, 6, 0]);
    assert_eq!((&a * 0).nnz(), 0);
    assert_eq!((-&b).to_dense(), vec![1, -4, 0, 0]);
    assert_eq!(a.to_dense(), vec![1, 0, 2, 0]);
}

#[test]
fn dot_and_floats() {
    let a = Sparse::from_dense(&[1.0, 0.0, 2.0, 0.5]);
    let b = Sparse::from_dense(&[3.0, 9.0, 0.0, 4.0]);
    assert_eq!(a.dot(&b), 5.0);
    let c = Sparse::from_dense(&[0i64, 0, 7]);
    assert_eq!(c.dot(&c), 49);
}

#[test]
#[should_panic(expected = "length mismatch")]
fn add_checks_length() {
    let _ = &Sparse::<i32>::new(2) + &Sparse::new(3);
}

#[test]
#[should_panic(expected = "length mismatch")]
fn dot_checks_length() {
    let _ = Sparse::<i32>::new(2).dot(&Sparse::new(3));
}

#[test]
fn equality_clone_debug() {
    let mut a = Sparse::from_dense(&[0, 5]);
    let b = a.clone();
    assert_eq!(a, b);
    a.set(1, 0);
    a.set(1, 5);
    assert_eq!(a, b);
    assert_ne!(Sparse::<i32>::new(2), Sparse::<i32>::new(3));
    assert!(format!("{a:?}").contains('5'));
}
