# Implementation

The `hashmap!` macro needs two arms:
1. An empty case (`hashmap!()`) that produces an empty `HashMap`.
2. A variadic case matching one or more `key => value` pairs (with an optional trailing comma), expanding to a `let mut hm = HashMap::new()` followed by an `insert` per pair, then returning `hm`.

The `HashMap` type is left for the caller to import and infer from the inserted key/value types (matching the required expansion exactly).

src/lib.rs
```rust
#[macro_export]
macro_rules! hashmap {
    () => {
        {
            let mut hm = HashMap::new();
            hm
        }
    };
    ($($key:expr => $value:expr),+ $(,)?) => {
        {
            let mut hm = HashMap::new();
            $(
                hm.insert($key, $value);
            )*
            hm
        }
    };
}

/// This module contains doctests, which allows writing tests where a code
/// snippet is supposed to fail to compile. These tests also have "ignore"
/// attributes, make sure to remove them when solving this exercise locally.
pub mod compile_fail_tests;
```