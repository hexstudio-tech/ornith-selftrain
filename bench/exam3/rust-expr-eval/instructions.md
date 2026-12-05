# Expression evaluator

Implement `eval(text, vars) -> Result<i64, EvalError>`, which computes an integer expression. `vars` is a
`HashMap<&str, i64>` with the values of the variables.

## Tokens

The text is first split into tokens, from left to right; spaces are skipped. A token is a number (ASCII digits), a name
(an ASCII letter or `_`, then ASCII letters, digits or `_`), or one of `+ - * / % ^ ( )`. Any other character is the error
`UnexpectedChar(position)`, where the position is a byte offset. This check covers the whole text before anything else.

## Grammar

From the lowest to the highest priority:

- `+` and `-` between two operands, left to right;
- `*`, `/` and `%`, left to right;
- `-` in front of an operand (it can repeat: `--3` is 3);
- `^` (power), right to left; its right side may start with `-`: `2^-1` is a valid expression;
- a number, a name, or an expression in parentheses.

So `-2^2` is -4 and `2^3^2` is 512. Syntax errors, the first one from the left:

- `UnexpectedEnd`: the text ends where an operand or a `)` is needed (also for an empty text);
- `UnexpectedToken(position)`: a token that cannot be there, for example in `1 2`, `(1))`, `* 3`, `()`.

## Evaluation

Only a text without syntax errors is evaluated. The left operand is computed before the right one, and the first error
stops everything:

- `UnknownVariable(name)`;
- `DivisionByZero` for `/` and `%` by 0;
- `NegativeExponent`;
- `Overflow` when a number in the text or any result does not fit in an `i64` (this includes `9223372036854775808`
  even when it follows a `-`).

`/` and `%` work like the Rust operators on `i64`; `0^0` is 1.

`EvalError` is a standard error that can be compared with `==` and that prints with `{}` as `unexpected character at 3`,
`unexpected end`, `unexpected token at 3`, `unknown variable: rate`, `division by zero`, `negative exponent`, `overflow`.
