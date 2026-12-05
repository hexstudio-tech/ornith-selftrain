Looking at this problem, I need to find "saddle points" - cells that are the maximum in their row AND the minimum in their column.

My approach:
1. Handle empty input cases
2. Precompute the maximum value of each row and minimum value of each column
3. Check each cell against these precomputed values

```rust
pub fn find_saddle_points(input: &[Vec<u64>]) -> Vec<(usize, usize)> {
    let rows = input.len();
    if rows == 0 {
        return Vec::new();
    }
    let cols = input[0].len();
    if cols == 0 {
        return Vec::new();
    }

    // Precompute the maximum value in each row.
    let row_max: Vec<u64> = input
        .iter()
        .map(|row| row.iter().copied().max().unwrap())
        .collect();

    // Precompute the minimum value in each column.
    let col_min: Vec<u64> = (0..cols)
        .map(|c| input.iter().map(|row| row[c]).min().unwrap())
        .collect();

    let mut result = Vec::new();
    for r in 0..rows {
        for c in 0..cols {
            let value = input[r][c];
            if value == row_max[r] && value == col_min[c] {
                result.push((r, c));
            }
        }
    }

    result
}
```

**Explanation:**

- **Empty handling:** If the matrix has no rows or no columns, there can be no saddle points, so we return an empty vector.
- **Precomputation:** Instead of scanning each row and column repeatedly for every cell (which would be slower), I compute the row maximums and column minimums once.
- **Comparison:** For each cell, I check if its value equals both the row's maximum and the column's minimum. Using `==` correctly handles ties — a value tied for largest in its row and smallest in its column still qualifies.
- **Order:** The nested loop iterates rows outermost, columns innermost, producing results in row-major order, which matches the expected output ordering.

This runs in O(rows × cols) time for the checks plus O(rows × cols) to precompute the row/column extremes, giving an overall linear-in-size complexity.