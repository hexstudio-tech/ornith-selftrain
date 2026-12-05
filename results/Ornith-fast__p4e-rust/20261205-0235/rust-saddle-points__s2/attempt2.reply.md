src/lib.rs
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