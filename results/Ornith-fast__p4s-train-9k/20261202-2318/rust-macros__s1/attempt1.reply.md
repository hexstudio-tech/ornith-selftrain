## Analysis

The `hashmap!()` macro needs to handle three cases:
1. Empty: `hashmap!()`
2. Multiple entries with the last one having a trailing comma (recursion eventually hits empty)
3. The recursion where the final entry has **no** trailing comma

The key insight is that the recursive rule should call itself to build up the map, then insert into the result. Let me trace through `hashmap!('a' => 3, 'b' => 11, 'z' => 32)`:

- Rule 1 matches `'a' => 3`, recursing on `'b' => 11, 'z' => 32`
- Rule 1 matches `'b' => 11`, recursing on `'z' => 32`
- Rule 2 matches `'z' => 32` (no trailing comma) — base case

Each level inserts into the map returned by the recursion, so all entries accumulate correctly.

src/lib.rs
```rust
#[macro_export]
macro_rules! hashmap {
    () => {
        let mut hm = HashMap::new();
        hm
    };
    ($key:expr => $value:expr, $($rest:tt)*) => {
        {
            let mut hm = hashmap!($($rest)*);
            hm.insert($key, $value);
            hm
        }
    };
    ($key:expr => $value:expr) => {
        {
            let mut hm = HashMap::new();
            hm.insert($key, $value);
            hm
        }
    };
}

/// This module contains doctests, which allows writing tests where a code
/// snippet is supposed to fail to compile. These tests also have "ignore"
/// attributes, make sure to remove them when solving this exercise locally.
pub mod compile_fail_tests;
```

Cargo.toml stays unchanged (only the standard library `HashMap` is needed), so no edits are required there.