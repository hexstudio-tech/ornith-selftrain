The tests use `.parse()` directly, which requires implementing `FromStr` for both `Version` and `Req`. Let me add those implementations.

The tests call:
- `s.parse().unwrap()` for both Version and Req
- `s.parse::<Version>()` returns `Result<Version, ParseError>`
- `s.parse::<Req>().err()` returns `Option<ParseError>`

So I need to implement `FromStr` for both, with `Err = ParseError`.