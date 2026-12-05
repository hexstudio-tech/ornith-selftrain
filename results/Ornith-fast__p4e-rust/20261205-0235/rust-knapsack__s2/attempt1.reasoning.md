Let me solve the 0/1 knapsack problem in Rust.

The task is to find the maximum value achievable given a maximum weight and a list of items, where each item can be taken at most once.

Let me implement a dynamic programming solution.

The standard 0/1 knapsack DP:
- `dp[w]` = maximum value achievable with weight limit `w`
- For each item, iterate `w` from `max_weight` down to `item.weight`, and update `dp[w] = max(dp[w], dp[w - item.weight] + item.value)`

Let me write this:

```rust
#[derive(Debug)]
pub struct Item {
    pub weight: u32,
    pub value: u32,
}

pub fn maximum_value(max_weight: u32, items: &[Item]) -> u32 {
    let max_weight = max_weight as usize;
    let mut dp = vec![0u32; max_weight + 1];

    for item in items {
        let weight = item.weight as usize;
        let value = item.value as usize;
        for w in (weight..=max_weight).rev() {
            dp[w] = dp[w].max(dp[w - weight] + value);
        }
    }

    dp[max_weight]
}
```

This is the classic 0/1 knapsack solution. Let me verify with the example:

Items:
- {weight: 5, value: 10}
- {weight: 4, value: 40}
- {weight: 6, value: 30}
- {weight: 4, value: 50}

max_weight = 10

Initial dp = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] (indices 0-10)

Item 1 (weight 5, value 10):
- w from 10 down to 5:
  - dp[10] = max(dp[10], dp[5] + 10) = max(0, 0+10) = 10
  - dp[9] = max(0, dp[4]+10) = 10
  - dp[8] = max(0, dp[3]+10) = 10
  - dp[7] = max(0, dp[2]+10) = 10
  - dp[6] = max(0, dp[1]+10) = 10
  - dp[5] = max(0, dp[0]+10) = 10

dp = [0, 0, 0, 0, 0, 10, 10, 10, 10, 10, 10]

Item 2 (weight 4, value 40):
- w from 10 down to 4:
  - dp[10] = max(10, dp[6]+40) = max(10, 10+40) = 50
  - dp[9] = max(10, dp[5]+40) = max(10, 10+40) = 50
  - dp[8] = max(10, dp[4]+40) = max(10, 0+40) = 40
  - dp[7] = max(10, dp[3]+40) = max(10, 0+40) = 40
  - dp[6] = max(10, dp[2]+40) = max(10, 0+40) = 40
  - dp[5] = max(10, dp[1]+40) = max(10, 0+40) = 40
  - dp[4] = max(0, dp[0]+40) = 40

dp = [0, 0, 0, 0, 40, 40, 40, 40, 40, 50, 50]

Item 3 (weight 6, value 30):
- w from 10 down to 6:
  - dp[10] = max(50, dp[4]+30) = max(50, 40+30) = 70
  - dp[9] = max(50, dp[3]+30) = max(50, 0+30) = 50
  - dp[8] = max(40, dp[2]+30) = max(40, 0+30) = 40
  - dp[7] = max(40, dp[1]+30) = max(40, 0+30) = 40
  - dp[6] = max(40, dp[0]+30) = max(40, 0+30) = 40

dp = [0, 0, 0, 0, 40, 40, 40, 40, 40, 50, 70]

Item 4 (weight 4, value 50):
- w from 10 down to 4:
  - dp[10] = max(70, dp[6]+50) = max(70, 40+50) = 90
  - dp[9] = max(50, dp[5]+50) = max(50, 40+50) = 90
  - dp[8] = max(40, dp[4]+50) = max(40, 40+50) = 90
  - dp[7] = max(40, dp[3]+50) = max(40, 0+50) = 50
  - dp[6] = max(40, dp[2]+50) = max(40, 0+50) = 50
  - dp[5] = max(40, dp[1]+50) = max(40, 0+50) = 50
  - dp[4] = max(40, dp[0]+50) = max(40, 0+50) = 50

dp = [0, 0, 0, 0, 50, 50, 50, 50, 90, 90, 90]

dp[10] = 90. Correct!

The solution works. Let me write the final file.

I should also consider edge cases:
- Empty items list: returns 0. Correct.
- max_weight = 0: dp has size 1, dp[0] = 0. Correct.

The solution looks good.