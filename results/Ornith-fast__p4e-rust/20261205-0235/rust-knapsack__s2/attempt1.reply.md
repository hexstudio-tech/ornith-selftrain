# Knapsack Problem Solution

I'll solve this using dynamic programming, which is the classic approach for the 0/1 knapsack problem.

The idea: maintain a DP array `dp[w]` representing the maximum value achievable with a weight limit of `w`. For each item, iterate the weight capacity from high to low (to ensure each item is used at most once), updating `dp[w] = max(dp[w], dp[w - weight] + value)`.

Let me verify with the example: items {5,10}, {4,40}, {6,30}, {4,50}, max weight 10. Taking items {4,40} and {4,50} gives weight 8 ≤ 10 and value 90. The DP correctly yields 90.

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
    let mut dp = vec![0u32; capacity + 1];

    for item in items {
        let weight = item.weight as usize;
        let value = item.value as usize;
        // Iterate from high to low so each item is only used once.
        for w in (weight..=capacity).rev() {
            dp[w] = dp[w].max(dp[w - weight] + value);
        }
    }

    dp[capacity]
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