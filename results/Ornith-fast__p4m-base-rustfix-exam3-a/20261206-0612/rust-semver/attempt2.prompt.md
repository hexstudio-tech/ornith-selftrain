The tests failed:
```
error[E0277]: the trait bound `semver::Version: FromStr` is not satisfied
 --> tests/semver.rs:4:7
  |
4 |     s.parse().unwrap()
  |       ^^^^^ the trait `FromStr` is not implemented for `semver::Version`
  |
  = help: the following other types implement trait `FromStr`:
            ByteString
            CString
            IpAddr
            Ipv4Addr
            Ipv6Addr
            NonZero<i128>
            NonZero<i16>
            NonZero<i32>
          and 32 others
note: required by a bound in `core::str::<impl str>::parse`
 --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/str/mod.rs:2776:4

error[E0277]: the trait bound `semver::Req: FromStr` is not satisfied
 --> tests/semver.rs:8:7
  |
8 |     s.parse().unwrap()
  |       ^^^^^ the trait `FromStr` is not implemented for `semver::Req`
  |
  = help: the following other types implement trait `FromStr`:
            ByteString
            CString
            IpAddr
            Ipv4Addr
            Ipv6Addr
            NonZero<i128>
            NonZero<i16>
            NonZero<i32>
          and 32 others
note: required by a bound in `core::str::<impl str>::parse`
 --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/str/mod.rs:2776:4

error[E0277]: the trait bound `semver::Version: FromStr` is not satisfied
  --> tests/semver.rs:27:22
   |
27 |         assert_eq!(s.parse::<Version>(), Err(ParseError::Version(s.to_string())), "{s}");
   |                      ^^^^^ the trait `FromStr` is not implemented for `semver::Version`
   |
   = help: the following other types implement trait `FromStr`:
             ByteString
             CString
             IpAddr
             Ipv4Addr
             Ipv6Addr
             NonZero<i128>
             NonZero<i16>
             NonZero<i32>
           and 32 others

error[E0277]: the trait bound `semver::Req: FromStr` is not satisfied
  --> tests/semver.rs:95:22
   |
95 |         assert_eq!(s.parse::<Req>().err(), Some(ParseError::Req(s.to_string())), "{s}");
   |                      ^^^^^ the trait `FromStr` is not implemented for `semver::Req`
   |
   = help: the following other types implement trait `FromStr`:
             ByteString
             CString
             IpAddr
             Ipv4Addr
             Ipv6Addr
             NonZero<i128>
             NonZero<i16>
             NonZero<i32>
           and 32 others

For more information about this error, try `rustc --explain E0277`.
error: could not compile `semver` (test "semver") due to 4 previous errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.