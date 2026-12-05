The error is a type mismatch: `dp` stores `u32` but `value` is `usize`. I'll make the DP array use `usize` internally and cast the result back to `u32`.

src/lib.rs
```rust
#[derive(Debug)]
pub struct Item {
    pub weight: u32,
    pub value: u32,
}

pub fn maximum_value(max_weight: u32, items: &[Item]) -> u32 {
    let capacity = max_weight as usize;
    // dp[w] holds the maximum value achievable with a weight limit of w.
    let mut dp = vec![0usize; capacity + 1];

    for item in items {
        let weight = item.weight as usize;
        let value = item.value as usize;
        // Iterate from high to low so each item is only used once.
        for w in (weight..=capacity).rev() {
            dp[w] = dp[w].max(dp[w - weight] + value);
        }
    }

    dp[capacity] as u32
}
```

Cargo.toml
```toml
[package]
name = "knapsack"
version = "0.1.0"
edition = "2024"

# Not all libraries from crates.io are available in Exercism's test runner.
# The full list of available libraries is here:
# https://github.com/exercism/rust-test-runner/blob/main/local-registry/Cargo.toml
[dependencies]
```