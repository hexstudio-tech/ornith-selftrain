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
