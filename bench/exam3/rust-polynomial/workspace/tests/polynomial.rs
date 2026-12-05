use polynomial::Poly;

fn p(c: &[i64]) -> Poly {
    Poly::new(c)
}

#[test]
fn coefficients_and_degree() {
    let q = p(&[1, 0, -3]);
    assert_eq!((q.coeff(0), q.coeff(1), q.coeff(2), q.coeff(9)), (1, 0, -3, 0));
    assert_eq!(q.degree(), Some(2));
    assert_eq!(p(&[4, 0, 0]).degree(), Some(0));
    assert_eq!(p(&[0, 0]).degree(), None);
    assert_eq!(Poly::default().degree(), None);
    assert_eq!(Poly::term(5, 7).coeff(7), 5);
    assert_eq!(Poly::term(0, 7).degree(), None);
}

#[test]
fn equal_however_built() {
    assert_eq!(p(&[1, 2, 0, 0]), p(&[1, 2]));
    assert_eq!(p(&[0, 0]), Poly::default());
    assert_eq!(Poly::term(3, 2), p(&[0, 0, 3]));
    assert_eq!(p(&[1, 1]) - p(&[1, 1]), Poly::default());
    assert_ne!(p(&[1, 2]), p(&[2, 1]));
}

#[test]
fn eval_and_derivative() {
    let q = p(&[1, -1, 3]);
    assert_eq!(q.eval(0), 1);
    assert_eq!(q.eval(2), 11);
    assert_eq!(q.eval(-3), 31);
    assert_eq!(Poly::default().eval(5), 0);
    assert_eq!(q.derivative(), p(&[-1, 6]));
    assert_eq!(p(&[7]).derivative(), Poly::default());
    assert_eq!(Poly::term(2, 5).derivative(), Poly::term(10, 4));
}

#[test]
fn arithmetic_on_values() {
    assert_eq!(p(&[1, 2]) + p(&[3, 0, 4]), p(&[4, 2, 4]));
    assert_eq!(p(&[1, 2, 3]) - p(&[1, 0, 3]), p(&[0, 2]));
    assert_eq!(p(&[1, 1]) * p(&[-1, 1]), p(&[-1, 0, 1]));
    assert_eq!(p(&[2, 3]) * Poly::default(), Poly::default());
    assert_eq!(-p(&[1, -2]), p(&[-1, 2]));
    assert_eq!(p(&[1, -2]) * 3, p(&[3, -6]));
    assert_eq!(p(&[1, -2]) * 0, Poly::default());
}

#[test]
fn arithmetic_on_references_keeps_the_operands() {
    let a = p(&[1, 1]);
    let b = p(&[0, 2]);
    assert_eq!(&a + &b, p(&[1, 3]));
    assert_eq!(&a - &b, p(&[1, -1]));
    assert_eq!(&a * &b, p(&[0, 2, 2]));
    assert_eq!(-&a, p(&[-1, -1]));
    assert_eq!(&(&a * &a) * &a, p(&[1, 3, 3, 1]));
    assert_eq!((a.clone(), b.clone()), (p(&[1, 1]), p(&[0, 2])));
}

#[test]
fn sum_of_many() {
    let total: Poly = (0..4).map(|e| Poly::term(1, e)).sum();
    assert_eq!(total, p(&[1, 1, 1, 1]));
    assert_eq!(Vec::<Poly>::new().into_iter().sum::<Poly>(), Poly::default());
}

#[test]
fn display() {
    assert_eq!(p(&[1, -1, 3]).to_string(), "3x^2 - x + 1");
    assert_eq!(p(&[2, 0, 0, -1]).to_string(), "-x^3 + 2");
    assert_eq!(p(&[0, 1]).to_string(), "x");
    assert_eq!(p(&[-5]).to_string(), "-5");
    assert_eq!(p(&[1]).to_string(), "1");
    assert_eq!(p(&[-1]).to_string(), "-1");
    assert_eq!(p(&[-1, 2]).to_string(), "2x - 1");
    assert_eq!(p(&[0, -1, 0, 1]).to_string(), "x^3 - x");
    assert_eq!(p(&[0, 0, -12]).to_string(), "-12x^2");
    assert_eq!(Poly::default().to_string(), "0");
}
