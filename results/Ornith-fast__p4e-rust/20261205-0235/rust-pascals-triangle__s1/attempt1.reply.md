Looking at this task, I need to implement Pascal's triangle where each row is built by summing adjacent values from the previous row.

Let me trace through the logic:
- Row 0: `[1]`
- Row N: starts and ends with `1`, middle values are sums of the two values above them

```rust
path/src/lib.rs
```

```rust
pub struct PascalsTriangle {
    rows: Vec<Vec<u32>>,
}

impl PascalsTriangle {
    pub fn new(row_count: u32) -> Self {
        let mut result: Vec<Vec<u32>> = Vec::new();

        for row_index in 0..row_count {
            let mut row: Vec<u32> = Vec::with_capacity((row_index + 1) as usize);

            for col_index in 0..=row_index {
                // The leftmost and rightmost values are always 1.
                if col_index == 0 || col_index == row_index {
                    row.push(1);
                } else {
                    // Otherwise, sum the two values directly above.
                    let prev_row = &result[row_index as usize - 1];
                    let left = prev_row[col_index as usize - 1];
                    let right = prev_row[col_index as usize];
                    row.push(left + right);
                }
            }

            result.push(row);
        }

        PascalsTriangle { rows: result }
    }

    pub fn rows(&self) -> Vec<Vec<u32>> {
        self.rows.clone()
    }
}
```

**Explanation:**

- The `PascalsTriangle` struct stores the computed rows.
- `new(row_count)` builds the triangle row by row:
  - For each row index `0..row_count`, it creates a row with `row_index + 1` values.
  - The first and last positions of each row are always `1` (the leftmost/rightmost cases where a neighbor is missing, treated as zero, so `1 + 0 = 1`).
  - Middle positions sum the two values above them from the previously built row.
- `rows()` returns a clone of the stored rows so the internal state remains private.
- When `row_count` is `0`, the loop doesn't execute and an empty `Vec` is returned, which is the correct behavior.