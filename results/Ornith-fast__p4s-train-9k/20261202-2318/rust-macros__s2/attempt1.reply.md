Looking at this problem, I need to implement a `hashmap!()` macro that:
1. Handles the empty case (`hashmap!()`)
2. Handles one or more `key => value` pairs, expanding to a block that creates a `HashMap`, inserts each pair, and returns it.

The key insight is using macro repetition (`$( ... )*`) to expand each key-value pair into an `hm.insert(...)` call.

Let me verify my logic against the expected expansion:
- `hashmap!('a' => 3, 'b' => 11, 'z' => 32)` → matches the `$($key:expr => $value:expr),+` rule, producing insertions for each pair. ✓
- `hashmap!()` → matches the empty rule. ✓

I'll also allow an optional trailing comma with `$(,)?` for good measure.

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

**How it works:**

- The first arm `() => { ... }` handles the empty case, creating an empty `HashMap` and returning it.
- The second arm `$(...)*` matches one or more comma-separated `key => value` pairs (with an optional trailing comma). The `$( hm.insert($key, $value); )*` repetition generates one `insert` call per pair.
- Both arms wrap everything in a block `{ ... }` that yields the populated `HashMap`, exactly matching the required expansion.
- `HashMap` resolves via normal name lookup at the call site (the test files import `std::collections::HashMap`), which is the standard pattern for exported macros.