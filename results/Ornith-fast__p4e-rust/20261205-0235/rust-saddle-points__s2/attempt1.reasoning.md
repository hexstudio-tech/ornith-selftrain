Let me analyze this problem. I need to find "saddle points" in a matrix - points that are the largest in their row and the smallest in their column.

The function signature is:
```rust
pub fn find_saddle_points(input: &[Vec<u64>]) -> Vec<(usize, usize)>
```

The indices should be 0-based (Rust convention), so I need to return 0-based indices.

Let me think about the algorithm:
1. For each cell (i, j), check if it's the largest in its row i AND the smallest in its column j.
2. If so, it's a saddle point.

Let me write the solution:

```rust
pub fn find_saddle_points(input: &[Vec<u64>]) -> Vec<(usize, usize)> {
    let mut saddle_points = Vec::new();
    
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
            
            // Check if largest in row
            let is_largest_in_row = (0..cols).all(|k| value >= input[i][k]);
            
            // Check if smallest in column
            let is_smallest_in_col = (0..rows).all(|k| value <= input[k][j]);
            
            if is_largest_in_row && is_smallest_in_col {
                saddle_points.push((i, j));
            }
        }
    }
    
    saddle_points
}
```

Let me verify with the example:
```
      ↓
      1  2  3  4
    |-----------
  1 | 9  8  7  8
→ 2 |[5] 3  2  4
  3 | 6  6  7  1
```

In 0-based indexing:
```
Row 0: 9  8  7  8
Row 1: 5  3  2  4
Row 2: 6  6  7  1
```

For cell (1, 0) with value 5:
- Row 1: 5, 3, 2, 4. Largest is 5. So 5 >= all. ✓
- Column 0: 9, 5, 6. Smallest is 5. So 5 <= all. ✓

So (1, 0) is a saddle point. Correct!

Wait, let me double check the edge cases. What if the matrix is empty (no rows)? Then we return empty. What if rows have different lengths? The problem probably assumes a rectangular matrix. Let me handle the case where cols might vary, but typically it's rectangular.

Actually, let me be careful. If `input` is empty, `input[0]` would panic. I handle that with `if input.is_empty()`.

If a row is empty (cols == 0), I return empty.

But what if rows have different lengths? That's an edge case that might not be tested. Let me use the first row's length as the column count, but that could panic if a different row is shorter. Let me just assume rectangular matrices as is standard.

Actually, to be safe, let me compute cols from the first row and assume all rows have the same length. This is the standard assumption.

Let me refine:

```rust
pub fn find_saddle_points(input: &[Vec<u64>]) -> Vec<(usize, usize)> {
    let saddle_points = Vec::new();
    
    if input.is_empty() {
        return saddle_points;
    }
    
    let rows = input.len();
    let cols = input[0].len();
    
    for i in 0..rows {
        for j in 0..cols {
            let value = input[i][j];
            let is_largest_in_row = (0..cols).all(|k| value >= input[i][k]);
            let is_smallest_in_col = (0..rows).all(|k| value <= input[k][j]);
            if is_largest_in_row && is_smallest_in_col {
                saddle_points.push((i, j));
            }
        }
    }
    
    saddle_points
}
```

This looks good. Let me also think about efficiency. The naive approach is O(rows * cols * (rows + cols)). For a student exercise, this is fine.

Let me verify the output ordering. The tests typically expect the points in row-major order. My approach iterates i first (rows), then j (columns), so it produces row-major order. Good.

Let me finalize the solution.

Actually, I want to make sure about the `let saddle_points = Vec::new();` - the type inference should work since we push tuples `(usize, usize)`.

The solution looks complete. Let me write it out.