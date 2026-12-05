#[derive(Debug)]
pub struct Item {
    pub weight: u32,
    pub value: u32,
}

pub fn maximum_value(max_weight: u32, items: &[Item]) -> u32 {
    let max_weight = max_weight as usize;
    // dp[w] holds the maximum value achievable with a knapsack of capacity w.
    let mut dp = vec![0u32; max_weight + 1];

    for item in items {
        let weight = item.weight as usize;
        let value = item.value;
        // Iterate from high to low so that each item is only considered once.
        for w in (weight..=max_weight).rev() {
            dp[w] = dp[w].max(dp[w - weight] + value);
        }
    }

    dp[max_weight]
}
