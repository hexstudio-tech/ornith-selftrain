path/src/lib.rs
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

    for row in 0..rows {
        for col in 0..cols {
            let value = input[row][col];

            // A saddle point is the largest value in its row...
            let largest_in_row = input[row].iter().all(|&x| x <= value);
            // ...and the smallest value in its column.
            let smallest_in_col = (0..rows).all(|r| input[r][col] >= value);

            if largest_in_row && smallest_in_col {
                result.push((row, col));
            }
        }
    }

    result
}
```