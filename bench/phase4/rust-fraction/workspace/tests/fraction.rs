use fraction::{Frac, FracError};
use std::collections::HashMap;

fn f(n: i64, d: i64) -> Frac {
    Frac::new(n, d).unwrap()
}

#[test]
fn reduced_with_positive_denominator() {
    let x = f(2, -4);
    assert_eq!((x.num(), x.den()), (-1, 2));
    assert_eq!((f(0, 5).num(), f(0, 5).den()), (0, 1));
    assert_eq!(f(-6, -9), f(2, 3));
    assert_eq!(Frac::new(1, 0), Err(FracError::ZeroDenominator));
    assert_eq!(Frac::from(7), f(14, 2));
}

#[test]
fn arithmetic() {
    let (a, b) = (f(1, 2), f(1, 3));
    assert_eq!(a + b, f(5, 6));
    assert_eq!(&a - &b, f(1, 6));
    assert_eq!(a * b, f(1, 6));
    assert_eq!(&a / &b, f(3, 2));
    assert_eq!(-a, f(-1, 2));
    assert_eq!(-&b, f(1, -3));
    assert_eq!(f(1, 6) + f(1, 3), f(1, 2));
}

#[test]
fn no_overflow_when_the_result_fits() {
    assert_eq!(f(i64::MAX, 2) * f(2, i64::MAX), Frac::from(1));
    assert_eq!(f(i64::MAX, 3) - f(i64::MAX, 3), Frac::from(0));
}

#[test]
#[should_panic(expected = "overflow")]
fn overflow_panics() {
    let _ = Frac::from(i64::MAX) + Frac::from(1);
}

#[test]
#[should_panic(expected = "division by zero")]
fn division_by_zero_panics() {
    let _ = f(1, 2) / Frac::from(0);
}

#[test]
fn order_and_hash() {
    let mut v = vec![f(1, 2), f(-3, 4), f(2, 3), Frac::from(0)];
    v.sort();
    assert_eq!(v, vec![f(-3, 4), Frac::from(0), f(1, 2), f(2, 3)]);
    assert!(f(1, 3) < f(1, 2));
    assert_eq!(f(5, 7).max(f(3, 4)), f(3, 4));
    let mut m = HashMap::new();
    m.insert(f(1, 2), "half");
    assert_eq!(m.get(&f(2, 4)), Some(&"half"));
}

#[test]
fn display() {
    assert_eq!(f(3, 4).to_string(), "3/4");
    assert_eq!(f(1, -2).to_string(), "-1/2");
    assert_eq!(f(10, 2).to_string(), "5");
    assert_eq!(f(0, 3).to_string(), "0");
    assert_eq!(f(-4, 2).to_string(), "-2");
}

#[test]
fn parse() {
    assert_eq!("3/4".parse::<Frac>(), Ok(f(3, 4)));
    assert_eq!("-6/8".parse::<Frac>(), Ok(f(-3, 4)));
    assert_eq!("5".parse::<Frac>(), Ok(Frac::from(5)));
    assert_eq!(" 7 / 2 ".parse::<Frac>(), Ok(f(7, 2)));
    assert_eq!("1/0".parse::<Frac>(), Err(FracError::ZeroDenominator));
    for bad in ["", "1/", "a/2", "1/2/3", "/3"] {
        assert_eq!(bad.parse::<Frac>(), Err(FracError::Invalid), "{bad:?}");
    }
}

#[test]
fn errors_print() {
    assert_eq!(FracError::ZeroDenominator.to_string(), "zero denominator");
    let e: Box<dyn std::error::Error> = Box::new(FracError::Invalid);
    assert_eq!(e.to_string(), "invalid fraction");
}
