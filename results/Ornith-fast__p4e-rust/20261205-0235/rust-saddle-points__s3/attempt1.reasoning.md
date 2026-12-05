Let me analyze this problem. I need to find saddle points in a matrix - points that are the largest in their row and smallest in their column.

Let me think about the approach:

1. For each cell (r, c), check if it's the maximum in its row r
2. Check if it's the minimum in its column c
3. If both conditions are true, it's a saddle point

The function returns `Vec<(usize, usize)>` where the tuples are (row, column) indices (0-based).

Let me write the code:

```rust
pub fn find_saddle_points(input: &[Vec<u64>]) -> Vec<(usize, usize)> {
    let mut result = Vec::new();
    
    let rows = input.len();
    if rows == 0 {
        return result;
    }
    let cols = input[0].len();
    if cols == 0 {
        return result;
    }
    
    for r in 0..rows {
        for c in 0..cols {
            let value = input[r][c];
            
            // Check if it's the max in its row
            let is_row_max = (0..cols).all(|col| value >= input[r][col]);
            
            // Check if it's the min in its column
            let is_col_min = (0..rows).all(|row| value <= input[row][c]);
            
            if is_row_max && is_col_min {
                result.push((r, c));
            }
        }
    }
    
    result
}
```

Wait, let me consider the edge cases. What if the matrix is not rectangular? The problem says it's a grid, so I'll assume it's rectangular. But let me handle it gracefully.

Actually, let me think about the return order. The test likely expects points in row-major order, which my code produces naturally.

Let me verify with the example:
```
      ↓
      1  2  3  4
    |-----------
  1 | 9  8  7  8
→ 2 |[5] 3  2  4
  3 | 6  6  7  1
```

Note: this uses 1-based indexing. In 0-based, the saddle point is at [1, 0].

Row 1 (0-based): 5, 3, 2, 4. Max is 5.
Column 0 (0-based): 9, 5, 6. Min is 5.

So value 5 at (1, 0) is both max in row and min in column. Correct.

Let me trace my code:
- r=1, c=0: value=5
  - is_row_max: 5>=9? No. So is_row_max is false.

Wait, that's wrong! Let me re-check.

Row 1 (0-based) is [5, 3, 2, 4]. But value at (1,0) is 5.
- 5 >= input[1][0]=5 ✓
- 5 >= input[1][1]=3 ✓
- 5 >= input[1][2]=2 ✓
- 5 >= input[1][3]=4 ✓
So is_row_max is true.

Column 0 (0-based) is [9, 5, 6].
- 5 <= input[0][0]=9 ✓
- 5 <= input[1][0]=5 ✓
- 5 <= input[2][0]=6 ✓
So is_col_min is true.

Great, so (1, 0) is found. 

My code is correct. Let me double check the example again. The grid:
```
9  8  7  8
5  3  2  4
6  6  7  1
```

Yes, that's what I traced.

Let me also consider the case where there might be multiple saddle points or none.

Let me refine the code. I think it's good. Let me also handle the empty input case properly.

Actually, if input is empty, rows=0, return empty. If input has rows but they're empty (cols=0), return empty.

Let me also think about whether I should handle ragged arrays. The problem seems to assume rectangular, so I'll use input[0].len() as cols. But if some rows are shorter, this could panic. Let me not worry about that for now since it's a grid.

Actually, to be safe, let me just use the standard approach. The tests for this exercise typically use rectangular matrices.

Let me finalize:

```rust
pub fn find_saddle_points(input: &[Vec<u64>]) -> Vec<(usize, usize)> {
    let mut result = Vec::new();
    
    let rows = input.len();
    if rows == 0 {
        return result;
    }
    let cols = input[0].len();
    if cols == 0 {
        return result;
    }
    
    for r in 0..rows {
        for c in 0..cols {
            let value = input[r][c];
            let is_row_max = (0..cols).all(|col| value >= input[r][col]);
            let is_col_min = (0..rows).all(|row| value <= input[row][c]);
            if is_row_max && is_col_min {
                result.push((r, c));
            }
        }
    }
    
    result
}
```

This looks good. Let me write the final answer.

I could also optimize by precomputing row maxes and column mins, but for clarity and the scope of this exercise, the straightforward approach is fine. But let me consider efficiency a bit.

Actually, a cleaner and more efficient approach:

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

    // Precompute the maximum value in each row
    let row_max: Vec<u64> = input.iter().map(|row| row.iter().copied().max().unwrap()).collect();

    // Precompute the minimum value in each column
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

This is O(rows * cols) for precomputation plus O(rows * cols) for the check, which is the same asymptotic complexity but with cleaner separation. Actually the first approach is also O(rows * cols * (rows + cols)). Let me use the optimized version.

Wait, there's a subtle issue with using `==` for the comparison. If there are duplicate values, a value could equal the row max and column min but there could be multiple cells with that value. But that's actually correct behavior - if a value is the max in its row (tied) and min in its column (tied), it should be considered a saddle point. The problem says "the largest in its row" and "the smallest in its column", which with ties means it's one of the largest/smallest. Using `==` handles this correctly.

Let me verify with the example again. row_max[1] = 5, col_min[0] = 5. value at (1,0) = 5. 5 == 5 && 5 == 5. Yes.

Both approaches work. Let me go with the optimized version for clarity and efficiency.

Actually, let me reconsider. The `.unwrap()` calls could panic if a row or column is empty, but I've already handled the empty case. If cols == 0, I return early. So row_max computation is fine. For col_min, each column has `rows` elements which is > 0, so `.min()` won't be None. Good.

Let me finalize with the optimized version.

Hmm, but actually I want to make sure the order of results matches what tests expect. The tests typically expect row-major order (sorted by row, then column). My nested loop with r outer and c inner produces row-major order. Good.

Let me write the final answer.