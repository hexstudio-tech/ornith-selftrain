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
