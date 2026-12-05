Looking at this problem, I need to implement the classic 0/1 knapsack algorithm using dynamic programming.

My approach:
- Use a 1D DP array `dp[w]` representing the maximum value achievable with weight limit `w`.
- For each item, iterate the weight limit **backwards** so each item is only counted once (0/1 constraint).
- Update `dp[w] = max(dp[w], dp[w - weight] + value)`.

Let me verify with the example: items {5,10},{4,40},{6,30},{4,50}, max_weight=10 → taking items 2 and 4 gives weight 8, value 90. ✓

src/lib.rs
```rust
#[derive(Debug)]
pub struct Item {
    pub weight: u32,
    pub value: u32,
}

pub fn maximum_value(max_weight: u32, items: &[Item]) -> u32 {
    let max_weight = max_weight as usize;
    // dp[w] holds the maximum value achievable with a weight limit of w.
    let mut dp = vec![0u32; max_weight + 1];

    for item in items {
        let weight = item.weight as usize;
        let value = item.value;
        // Iterate backwards so each item is used at most once.
        for w in (weight..=max_weight).rev() {
            dp[w] = (dp[w - weight].saturating_add(value)).max(dp[w]);
        }
    }

    dp[max_weight]
}
```

The key insight is iterating `w` in reverse: this guarantees that when we compute `dp[w]`, the value `dp[w - weight]` still reflects the state *before* the current item was considered, enforcing the "take only one of each item" rule. I used `saturating_add` to prevent potential overflow panics in debug builds.