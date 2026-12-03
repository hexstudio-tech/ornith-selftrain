use std::collections::HashMap;
use time_span::{ParseSpanError as E, Span};

fn secs(text: &str) -> Result<u64, E> {
    text.parse::<Span>().map(|s| s.as_secs())
}

#[test]
fn parses_components() {
    assert_eq!(secs("5s"), Ok(5));
    assert_eq!(secs("1h30m"), Ok(5400));
    assert_eq!(secs("1w2d3h4m5s"), Ok(788_645));
    assert_eq!(secs("90m"), Ok(5400));
    assert_eq!(secs("007s"), Ok(7));
    assert_eq!(secs("0h"), Ok(0));
}

#[test]
fn malformed_text() {
    assert_eq!(secs(""), Err(E::Empty));
    assert_eq!(secs("h"), Err(E::ExpectedNumber(0)));
    assert_eq!(secs("1h m"), Err(E::ExpectedNumber(2)));
    assert_eq!(secs("-1h"), Err(E::ExpectedNumber(0)));
    assert_eq!(secs("12"), Err(E::MissingUnit(2)));
    assert_eq!(secs("1h30"), Err(E::MissingUnit(4)));
    assert_eq!(secs("1 h"), Err(E::MissingUnit(1)));
    assert_eq!(secs("1hè"), Err(E::ExpectedNumber(2)));
    assert_eq!(secs("1è"), Err(E::MissingUnit(1)));
}

#[test]
fn units_are_checked() {
    assert_eq!(secs("5min"), Err(E::UnknownUnit("min".into())));
    assert_eq!(secs("5H"), Err(E::UnknownUnit("H".into())));
    assert_eq!(secs("5m1h"), Err(E::OutOfOrder("h".into())));
    assert_eq!(secs("5m1m"), Err(E::OutOfOrder("m".into())));
}

#[test]
fn overflow_and_order_of_the_checks() {
    assert_eq!(secs("18446744073709551615s"), Ok(u64::MAX));
    assert_eq!(secs("18446744073709551616s"), Err(E::Overflow));
    assert_eq!(secs("99999999999999999999w"), Err(E::Overflow));
    assert_eq!(secs("1m18446744073709551615s"), Err(E::Overflow));
    assert_eq!(secs("99999999999999999999x"), Err(E::UnknownUnit("x".into())));
    assert_eq!(secs("99999999999999999999s1"), Err(E::Overflow));
}

#[test]
fn errors_are_standard_errors() {
    let text = |e: E| -> String {
        let boxed: Box<dyn std::error::Error> = Box::new(e);
        boxed.to_string()
    };
    assert_eq!(text(E::Empty), "empty span");
    assert_eq!(text(E::ExpectedNumber(3)), "expected a number at 3");
    assert_eq!(text(E::MissingUnit(3)), "missing unit at 3");
    assert_eq!(text(E::UnknownUnit("min".into())), "unknown unit: min");
    assert_eq!(text(E::OutOfOrder("h".into())), "unit out of order: h");
    assert_eq!(text(E::Overflow), "span too long");
}

#[test]
fn prints_the_standard_form() {
    for (n, want) in [(0, "0s"), (59, "59s"), (60, "1m"), (3661, "1h1m1s"), (604_800, "1w"), (788_645, "1w2d3h4m5s"), (86_401, "1d1s")] {
        assert_eq!(Span::from_secs(n).to_string(), want);
        assert_eq!(secs(want), Ok(n));
    }
}

#[test]
fn arithmetic() {
    let (a, b) = (Span::from_secs(50), Span::from_secs(20));
    let mut c = a + b;
    c += a;
    assert_eq!(c, Span::from_secs(120));
    assert_eq!(a * 3, Span::from_secs(150));
}

#[test]
fn sums_of_values_and_of_references() {
    let all = vec![Span::from_secs(1), Span::from_secs(2), Span::from_secs(4)];
    assert_eq!(all.iter().sum::<Span>().as_secs(), 7);
    assert_eq!(all.into_iter().sum::<Span>().as_secs(), 7);
    assert_eq!(Vec::<Span>::new().into_iter().sum::<Span>(), Span::default());
}

#[test]
fn can_be_sorted_hashed_and_debugged() {
    let mut v: Vec<Span> = ["1h", "90s", "2m"].iter().map(|t| t.parse().unwrap()).collect();
    v.sort();
    assert_eq!(v.iter().map(Span::to_string).collect::<Vec<_>>(), vec!["1m30s", "2m", "1h"]);
    let names = HashMap::from([(v[0], "short"), (v[2], "long")]);
    assert_eq!(names[&Span::from_secs(90)], "short");
    assert!(!format!("{:?}", v[0]).is_empty());
}
