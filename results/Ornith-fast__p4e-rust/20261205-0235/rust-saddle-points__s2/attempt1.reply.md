# Analysis

I need to find "saddle points" — cells that are simultaneously the largest in their row and the smallest in their column. The function should return **0-based** indices (per the Rust convention note).

My approach:
- Handle empty input gracefully (avoid panics on `input[0]`).
- For each cell `(i, j)`, check if its value is `>=` every value in row `i` AND `<=` every value in column `j`.
- Iterate row-major so results come out in the expected order.

# Solution

src/lib.rs
```rust
pub fn find_saddle_points(input: &[Vec<u64>]) -> Vec<(usize, usize)> {
    let saddle_points = Vec::new();

    if input.is_empty() {
        return saddle_points;
    }

    let rows = input.len();
    let cols = input[0].len();

    if cols == 0 {
        return saddle_points;
    }

    for i in 0..rows {
        for j in 0..cols {
            let value = input[i][j];

            // Largest in its row
            let is_largest_in_row = (0..cols).all(|k| value >= input[i][k]);
            // Smallest in its column
            let is_smallest_in_col = (0..rows).all(|k| value <= input[k][j]);

            if is_largest_in_row && is_smallest_in_col {
                saddle_points.push((i, j));
            }
        }
    }

    saddle_points
}
```

## Verification against the example

The example matrix (converted to 0-based indices):

```
Row 0: 9  8  7  8
Row 1: 5  3  2  4
Row 2: 6  6  7  1
```

- Cell `(1, 0)` has value `5`.
  - Row 1 is `5, 3, 2, 4` → `5` is the largest ✓
  - Column 0 is `9, 5, 6` → `5` is the smallest ✓
- Result: `[(1, 0)]` — matching the expected spot `[2, 1]` in 1-based coordinates.

Edge cases handled: empty matrix (`input.is_empty()`) and empty rows (`cols == 0`) both return an empty `Vec` without panicking.