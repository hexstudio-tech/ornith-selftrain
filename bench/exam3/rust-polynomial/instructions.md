# Polynomial

Implement `Poly`, a polynomial in `x` with `i64` coefficients.

- `Poly::new(&[c0, c1, c2, ...])` is `c0 + c1·x + c2·x² + ...`; `Poly::term(c, n)` is `c·xⁿ`; `Poly::default()` is zero;
- `.coeff(n)` is the coefficient of `xⁿ` (0 if absent); `.degree()` is `None` for the zero polynomial, otherwise the largest
  exponent with a coefficient different from 0;
- `.eval(x)` is the value at `x`; `.derivative()`;
- `+`, `-` and `*` between two polynomials, both as `Poly op Poly` and as `&Poly op &Poly`; `-p` and `-&p`; `p * k` with an
  `i64`; `.sum::<Poly>()` on an iterator of `Poly`;
- polynomials are `Clone` and `Debug`, and are equal (`==`) when all their coefficients are equal, however they were built;
- `{}` prints the terms from the largest exponent, skipping those with coefficient 0. A term is `cx^n`; the exponent is
  left out when it is 1 (`cx`) and `x` is left out when it is 0 (`c`). A coefficient 1 or -1 is not written, except in the
  constant term. The first term starts with `-` if negative; the next ones are joined by ` + ` or ` - `. Zero is `0`.
  Examples: `3x^2 - x + 1`, `-x^3 + 2`, `x`, `-5`, `2x - 1`.
