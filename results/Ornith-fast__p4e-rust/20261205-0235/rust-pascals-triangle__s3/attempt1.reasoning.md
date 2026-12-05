Let me analyze this task. I need to implement Pascal's triangle in Rust.

The struct `PascalsTriangle` has:
- `new(row_count: u32) -> Self` - creates the triangle
- `rows(&self) -> Vec<Vec<u32>>` - returns the rows

Let me think about the implementation:

1. `new` should store the row_count
2. `rows` should compute and return the Pascal's triangle

Let me write the implementation:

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
                    let prev_row = &triangle[row_index as usize - 1];
                    let value = prev_row[col_index as usize - 1] + prev_row[col_index as usize];
                    row.push(value);
                }
            }
            triangle.push(row);
        }
        
        triangle
    }
}
```

This looks correct. Let me verify with the example:
- Row 0 (row_index=0): col 0, push 1. Row = [1]
- Row 1 (row_index=1): col 0, push 1; col 1 (== row_index), push 1. Row = [1, 1]
- Row 2 (row_index=2): col 0, push 1; col 1, prev_row = [1,1], value = prev_row[0] + prev_row[1] = 2; col 2 (== row_index), push 1. Row = [1, 2, 1]
- Row 3 (row_index=3): col 0, push 1; col 1, prev_row = [1,2,1], value = prev_row[0] + prev_row[1] = 3; col 2, value = prev_row[1] + prev_row[2] = 3; col 3, push 1. Row = [1, 3, 3, 1]
- Row 4 (row_index=4): col 0, push 1; col 1, prev_row = [1,3,3,1], value = 1+3 = 4; col 2, value = 3+3 = 6; col 3, value = 3+1 = 4; col 4, push 1. Row = [1, 4, 6, 4, 1]

This matches the example.

Let me consider edge cases:
- row_count = 0: The loop `0..0` doesn't execute, returns empty vector. Correct.

The implementation looks good. Let me finalize.