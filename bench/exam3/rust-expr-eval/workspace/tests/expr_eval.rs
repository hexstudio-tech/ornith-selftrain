use expr_eval::{eval, EvalError as E};
use std::collections::HashMap;

fn ev(text: &str) -> Result<i64, E> {
    let vars = HashMap::from([("x", 7), ("rate_2", -3), ("big", i64::MAX), ("_", 1)]);
    eval(text, &vars)
}

#[test]
fn numbers_names_and_spaces() {
    assert_eq!(ev("42"), Ok(42));
    assert_eq!(ev("  x "), Ok(7));
    assert_eq!(ev("rate_2"), Ok(-3));
    assert_eq!(ev("_"), Ok(1));
    assert_eq!(ev("007"), Ok(7));
}

#[test]
fn priorities_and_direction() {
    assert_eq!(ev("1 + 2 * 3"), Ok(7));
    assert_eq!(ev("(1 + 2) * 3"), Ok(9));
    assert_eq!(ev("10 - 4 - 3"), Ok(3));
    assert_eq!(ev("100 / 10 / 5"), Ok(2));
    assert_eq!(ev("2 * 3 % 4"), Ok(2));
    assert_eq!(ev("2^3^2"), Ok(512));
    assert_eq!(ev("2*x^2"), Ok(98));
}

#[test]
fn minus_in_front() {
    assert_eq!(ev("-2^2"), Ok(-4));
    assert_eq!(ev("(-2)^2"), Ok(4));
    assert_eq!(ev("--3"), Ok(3));
    assert_eq!(ev("2 - -3"), Ok(5));
    assert_eq!(ev("-x * 2"), Ok(-14));
    assert_eq!(ev("2^-0"), Ok(1));
    assert_eq!(ev("-(1 + 2)"), Ok(-3));
}

#[test]
fn rust_division_and_powers() {
    assert_eq!(ev("-7 / 2"), Ok(-3));
    assert_eq!(ev("-7 % 2"), Ok(-1));
    assert_eq!(ev("7 % -2"), Ok(1));
    assert_eq!(ev("0^0"), Ok(1));
}

#[test]
fn characters_that_are_not_tokens() {
    assert_eq!(ev("1 + $"), Err(E::UnexpectedChar(4)));
    assert_eq!(ev("1 2 $"), Err(E::UnexpectedChar(4)));
    assert_eq!(ev("1\t+ 2"), Err(E::UnexpectedChar(1)));
    assert_eq!(ev("è + 1"), Err(E::UnexpectedChar(0)));
    assert_eq!(ev("1 + è"), Err(E::UnexpectedChar(4)));
    assert_eq!(ev("x.y"), Err(E::UnexpectedChar(1)));
}

#[test]
fn syntax_errors() {
    assert_eq!(ev(""), Err(E::UnexpectedEnd));
    assert_eq!(ev("   "), Err(E::UnexpectedEnd));
    assert_eq!(ev("1 +"), Err(E::UnexpectedEnd));
    assert_eq!(ev("(1 + 2"), Err(E::UnexpectedEnd));
    assert_eq!(ev("-"), Err(E::UnexpectedEnd));
    assert_eq!(ev("1 2"), Err(E::UnexpectedToken(2)));
    assert_eq!(ev("(1))"), Err(E::UnexpectedToken(3)));
    assert_eq!(ev("* 3"), Err(E::UnexpectedToken(0)));
    assert_eq!(ev("()"), Err(E::UnexpectedToken(1)));
    assert_eq!(ev("(1 2)"), Err(E::UnexpectedToken(3)));
    assert_eq!(ev("2 ^ * 3"), Err(E::UnexpectedToken(4)));
    assert_eq!(ev("x y"), Err(E::UnexpectedToken(2)));
}

#[test]
fn syntax_before_evaluation() {
    assert_eq!(ev("1 / 0 +"), Err(E::UnexpectedEnd));
    assert_eq!(ev("nope 1"), Err(E::UnexpectedToken(5)));
}

#[test]
fn evaluation_errors_left_to_right() {
    assert_eq!(ev("nope"), Err(E::UnknownVariable("nope".into())));
    assert_eq!(ev("1 / 0"), Err(E::DivisionByZero));
    assert_eq!(ev("1 % (x - 7)"), Err(E::DivisionByZero));
    assert_eq!(ev("1 / 0 + nope"), Err(E::DivisionByZero));
    assert_eq!(ev("nope + 1 / 0"), Err(E::UnknownVariable("nope".into())));
    assert_eq!(ev("2 ^ -1"), Err(E::NegativeExponent));
    assert_eq!(ev("0 ^ rate_2"), Err(E::NegativeExponent));
}

#[test]
fn overflow() {
    assert_eq!(ev("big"), Ok(i64::MAX));
    assert_eq!(ev("big + 1"), Err(E::Overflow));
    assert_eq!(ev("-big - 1"), Ok(i64::MIN));
    assert_eq!(ev("(-big - 1) / -1"), Err(E::Overflow));
    assert_eq!(ev("(-big - 1) % -1"), Err(E::Overflow));
    assert_eq!(ev("-(-big - 1)"), Err(E::Overflow));
    assert_eq!(ev("9223372036854775807"), Ok(i64::MAX));
    assert_eq!(ev("-9223372036854775808"), Err(E::Overflow));
    assert_eq!(ev("99999999999999999999 + nope"), Err(E::Overflow));
    assert_eq!(ev("2 ^ 63"), Err(E::Overflow));
    assert_eq!(ev("2 ^ 4294967296"), Err(E::Overflow));
}

#[test]
fn errors_are_printable_standard_errors() {
    fn standard<T: std::error::Error + Clone>(_: &T) {}
    let all = [
        (E::UnexpectedChar(3), "unexpected character at 3"),
        (E::UnexpectedEnd, "unexpected end"),
        (E::UnexpectedToken(3), "unexpected token at 3"),
        (E::UnknownVariable("rate".into()), "unknown variable: rate"),
        (E::DivisionByZero, "division by zero"),
        (E::NegativeExponent, "negative exponent"),
        (E::Overflow, "overflow"),
    ];
    for (e, text) in all {
        standard(&e);
        assert_eq!(e.to_string(), text);
    }
}
