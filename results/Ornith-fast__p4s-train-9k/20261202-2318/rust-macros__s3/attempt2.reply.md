The error is that the macro references `HashMap` without a path, so it fails when the caller hasn't imported `HashMap` into scope (the test only annotates the type as `::std::collections::HashMap`). I'll make the macro use the fully-qualified path.

src/lib.rs
```rust
#[macro_export]
macro_rules! hashmap {
    () => {
        {
            let mut hm = ::std::collections::HashMap::new();
            hm
        }
    };
    ($($key:expr => $value:expr),+ $(,)?) => {
        {
            let mut hm = ::std::collections::HashMap::new();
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