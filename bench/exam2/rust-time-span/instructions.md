# Time span

Implement `Span`, a length of time in whole seconds (a `u64`), written like `1w2d3h4m5s`.

Units: `w` (7 days), `d`, `h`, `m`, `s`.

## Parsing

`"1h30m".parse::<Span>()` reads one or more components, each one ASCII digits followed by a unit, without spaces. The units
must go from larger to smaller, each at most once. Numbers may be larger than usual (`90m`) and may have leading zeros.

Errors are values of `ParseSpanError`. The text is read from left to right and the first problem is reported. Positions are
byte offsets in the text. Inside one component the checks are done in the order of this list:

- `Empty`: the text is empty;
- `ExpectedNumber(position)`: there is no digit where a component should start;
- `MissingUnit(position)`: no ASCII letter follows the digits; the position is the one right after the digits;
- `UnknownUnit(unit)`: the letters after the number (all the consecutive ASCII letters) are not a unit;
- `OutOfOrder(unit)`: the unit is not smaller than the one before it;
- `Overflow`: the number or the total does not fit in a `u64` of seconds.

`ParseSpanError` is a standard error (`std::error::Error`), comparable with `==`, and prints with `{}` as:
`empty span`, `expected a number at 3`, `missing unit at 3`, `unknown unit: min`, `unit out of order: h`, `span too long`.

## Other operations

- `Span::from_secs(n)` and `.as_secs()`;
- `{}` prints the shortest standard form, largest units first, without zero components: 3661 seconds are `1h1m1s`. Zero is
  `0s`;
- spans can be copied, compared, sorted, used as keys of a `HashMap`, and printed with `{:?}`; the default is zero;
- `a + b`, `a += b`, `a * 3` (a `u64`), and `.sum::<Span>()` on an iterator of `Span` **or** of `&Span`.
