Looking at this task, I need to implement Pascal's triangle. The `new` function creates the triangle with the given row count, and `rows` returns the computed rows.

Let me trace through the logic:
- Row 0 has 1 value (`1`)
- Each subsequent row has `row_index + 1` values
- Edge values are always `1`
- Middle values are the sum of the two values above them

I'll store the computed triangle in the struct so `rows()` can return it.

src/lib.rs
```rust
pub struct PascalsTriangle {
    rows: Vec<Vec<u32>>,
}

impl PascalsTriangle {
    pub fn new(row_count: u32) -> Self {
        let mut triangle: Vec<Vec<u32>> = Vec::new();
        for row_index in 0..row_count {
            let mut row: Vec<u32> = Vec::with_capacity((row_index + 1) as usize);
            for col_index in 0..=row_index {
                if col_index == 0 || col_index == row_index {
                    row.push(1);
                } else {
                    let prev_row = &triangle[row_index as usize - 1];
                    let value = prev_row[col_index as usize - 1] + prev_row[col_index as usize];
                    row.push(value);
                }
            }
            triangle.push(row);
        }
        PascalsTriangle { rows: triangle }
    }

    pub fn rows(&self) -> Vec<Vec<u32>> {
        self.rows.clone()
    }
}
```

The implementation:
- `new` builds each row iteratively. For each position, if it's the leftmost or rightmost (index `0` or equal to `row_index`), it pushes `1`. Otherwise it sums the two values directly above it from the previous row.
- `rows` returns a clone of the stored triangle.
- Edge case `row_count == 0` correctly produces an empty triangle since the loop doesn't execute.