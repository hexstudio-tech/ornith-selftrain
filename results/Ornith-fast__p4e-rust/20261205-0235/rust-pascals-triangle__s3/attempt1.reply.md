# Analysis

I need to implement Pascal's triangle in Rust. The struct needs:
- `new(row_count)` to store the number of rows
- `rows()` to compute the triangle

**Approach:** Build each row iteratively. The first and last element of every row is `1`. For middle positions, sum the two values directly above it from the previous row.

Let me verify with the example:
- Row 0: `[1]`
- Row 1: `[1, 1]`
- Row 2: `[1, 2, 1]` (middle = 1+1)
- Row 3: `[1, 3, 3, 1]`
- Row 4: `[1, 4, 6, 4, 1]` (middle 6 = 3+3) ✓

Edge case: `row_count = 0` should return an empty `Vec`, which the `for` loop naturally handles.

# Solution

src/lib.rs
```rust
pub struct PascalsTriangle {
    row_count: u32,
}

impl PascalsTriangle {
    pub fn new(row_count: u32) -> Self {
        PascalsTriangle { row_count }
    }

    pub fn rows(&self) -> Vec<Vec<u32>> {
        let mut triangle: Vec<Vec<u32>> = Vec::with_capacity(self.row_count as usize);

        for row_index in 0..self.row_count {
            let mut row: Vec<u32> = Vec::with_capacity((row_index + 1) as usize);

            for col_index in 0..=row_index {
                if col_index == 0 || col_index == row_index {
                    row.push(1);
                } else {
                    let prev_row = &triangle[(row_index - 1) as usize];
                    let value = prev_row[(col_index - 1) as usize] + prev_row[col_index as usize];
                    row.push(value);
                }
            }

            triangle.push(row);
        }

        triangle
    }
}
```