The tests require `CsvError` to implement `std::error::Error` and `std::fmt::Display`. Let me add those implementations.

The Display format:
- `line 3: unclosed quote`
- `line 2: bad quote`
- `line 4: expected 3 fields, found 2`

Let me add the Display and Error implementations.