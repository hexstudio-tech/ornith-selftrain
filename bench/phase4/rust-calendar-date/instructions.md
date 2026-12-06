# Calendar date

Implement `Date`, a day of the proleptic Gregorian calendar between year 1 and year 9999, without any external crate.

- `Date::new(year, month, day) -> Result<Date, DateError>`: `DateError::OutOfRange` if the year is not in 1..=9999,
  `DateError::InvalidMonth` if the month is not 1..=12, `DateError::InvalidDay` if the day does not exist in that month
  (leap years: divisible by 4, except centuries not divisible by 400).
- `.year()`, `.month()`, `.day()`, `.weekday() -> Weekday` (`Weekday::Mon` … `Weekday::Sun`; 2000-01-01 was a Saturday),
  `.ordinal()` (day of the year, 1-based).
- `date + Days(n)` and `date - Days(n)` (`n: i64`, may be negative) give a new date and panic with `date out of range`
  outside year 1..=9999; `a - b` between two dates gives the signed number of days as `i64`.
- `.add_months(n: i32)`: same day in the month `n` months later or earlier; if that day does not exist, the last day of
  that month (2024-01-31 plus 1 month is 2024-02-29); `Err(DateError::OutOfRange)` outside the range.
- Dates are ordered, hashable, `Copy`; `{}` prints `2024-02-09` (four-digit year with leading zeros: `0042-01-01`).
- `"2024-02-09".parse::<Date>()`: exactly `YYYY-MM-DD` with digits only; `DateError::Format` for any other shape, and the
  errors above for impossible values.
- `DateError` is a standard error and prints as `year out of range`, `invalid month`, `invalid day` and
  `expected YYYY-MM-DD`.
