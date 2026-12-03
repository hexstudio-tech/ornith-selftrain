# Solution

The key insight is that `HashMap::insert` only takes a single key-value pair, so I need to generate one `insert` call per matched pair using a macro repetition. I also handle the empty case and an optional trailing comma.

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
            )+
            hm
        }
    };
}

/// This module contains doctests, which allows writing tests where a code
/// snippet is supposed to fail to compile. These tests also have "ignore"
/// attributes, make sure to remove them when solving this exercise locally.
pub mod compile_fail_tests;
```

Cargo.toml
```toml
[package]
name = "macros"
version = "0.1.0"
edition = "2024"

# Not all libraries from crates.io are available in Exercism's test runner.
# The full list of available libraries is here:
# https://github.com/exercism/rust-test-runner/blob/main/local-registry/Cargo.toml
[dependencies]
```

## Explanation

- **Empty arm** `()`: matches `hashmap!()` and produces an empty, mutable `HashMap`.
- **Generic arm** `($($key:expr => $value:expr),+ $(,)?)`: captures one or more `expr => expr` pairs separated by commas, with an optional trailing comma via `$(,)?`.
- **Body repetition** `$( hm.insert($key, $value); )+`: expands to one `insert` statement per matched pair, exactly matching the target expansion:
  ```rust
  {
      let mut hm = HashMap::new();
      hm.insert('a', 3);
      hm.insert('b', 11);
      hm.insert('z', 32);
      hm
  }
  ```

Note: `HashMap` must be in scope where the macro is used (e.g. `use std::collections::HashMap;`), which is standard for such macros. The `compile_fail_tests` module is left untouched since it isn't among the editable files.