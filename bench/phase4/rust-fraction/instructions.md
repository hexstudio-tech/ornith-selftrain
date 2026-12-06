# Fraction

Implement `Frac`, an exact rational number with `i64` numerator and denominator.

- `Frac::new(num, den) -> Result<Frac, FracError>`: `FracError::ZeroDenominator` if `den` is 0. The value is always kept
  reduced, with a positive denominator: `Frac::new(2, -4)` is `-1/2`, `Frac::new(0, 5)` is `0/1`.
- `Frac::from(n: i64)` gives `n/1`. `.num()` and `.den()` return the reduced parts.
- `+ - * /` between two `Frac` values (by value and by reference, e.g. `&a + &b`), and unary `-` (on `Frac` and on
  `&Frac`). Division by zero panics
  with the message `division by zero`. Overflow of `i64` in any operation panics with the message `overflow` (reduce
  before multiplying, so results that fit do not overflow: `Frac::new(i64::MAX, 2) * Frac::new(2, i64::MAX)` is `1/1`).
- Fractions are ordered by value (`<`, `max`, `sort`), equal when their values are equal, and usable as `HashMap` keys.
- `{}` prints `3/4`, `-1/2`, and whole numbers without denominator: `5`, `0`, `-2`.
- `"3/4".parse::<Frac>()`, also `"-6/8"` (gives `-3/4`), `"5"` and spaces around each number: `" 7 / 2 "`. Errors:
  `FracError::ZeroDenominator` and `FracError::Invalid` for anything else (empty, `"1/"`, `"/3"`, `"a/2"`, `"1/2/3"`).
- `FracError` prints as `zero denominator` and `invalid fraction` and is a standard error.
