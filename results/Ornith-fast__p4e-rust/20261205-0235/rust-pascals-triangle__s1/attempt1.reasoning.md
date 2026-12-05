Let me solve this Pascal's triangle problem in Rust.

The task is to implement `PascalsTriangle` struct with:
- `new(row_count: u32) -> Self` - creates Pascal's triangle with `row_count` rows
- `rows(&self) -> Vec<Vec<u32>>` - returns the rows

Let me implement this.

```rust
pub struct PascalsTriangle {
    rows: Vec<Vec<u32>>,
}

impl PascalsTriangle {
    pub fn new(row_count: u32) -> Self {
        let mut result: Vec<Vec<u32>> = Vec::new();
        for row_index in 0..row_count {
            let mut row: Vec<u32> = Vec::new();
            for col_index in 0..=row_index {
                if col_index == 0 || col_index == row_index {
                    row.push(1);
                } else {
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

This looks correct. Let me verify with the example.

Row 0: [1]
Row 1: [1, 1]
Row 2: [1, 2, 1]
Row 3: [1, 3, 3, 1]
Row 4: [1, 4, 6, 4, 1]

For row 4, col 2: prev_row = [1, 3, 3, 1], left = prev_row[1] = 3, right = prev_row[2] = 3, so 6. Correct.

Let me also consider the edge case where row_count is 0, which should return an empty vector. That works with the loop not executing.

The `rows` method returns a clone of the internal rows. This is a reasonable design.

Let me finalize the code.