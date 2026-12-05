Looking at this problem, I need to fill a square matrix in a clockwise spiral pattern starting from the top-left corner.

My approach uses four boundaries (top, bottom, left, right) that shrink inward as I fill each layer. I use `i32` for the boundaries to safely handle the decrement operations without underflow (e.g., when size is 1).

Let me trace through size 4 to verify:
- Fill top row (1,2,3,4), move top down
- Fill right column (5,6,7), move right left  
- Fill bottom row (8,9,10), move bottom up
- Fill left column (11,12), move left right
- Continue inward for the center

```rust
pub fn spiral_matrix(size: u32) -> Vec<Vec<u32>> {
    let mut matrix = vec![vec![0; size as usize]; size as usize];
    if size == 0 {
        return matrix;
    }

    let mut top = 0i32;
    let mut bottom = size as i32 - 1;
    let mut left = 0i32;
    let mut right = size as i32 - 1;
    let mut num = 1u32;

    while top <= bottom && left <= right {
        // Move right along the top row
        for col in left..=right {
            matrix[top as usize][col as usize] = num;
            num += 1;
        }
        top += 1;

        // Move down along the right column
        for row in top..=bottom {
            matrix[row as usize][right as usize] = num;
            num += 1;
        }
        right -= 1;

        // Move left along the bottom row
        if top <= bottom {
            for col in (left..=right).rev() {
                matrix[bottom as usize][col as usize] = num;
                num += 1;
            }
            bottom -= 1;
        }

        // Move up along the left column
        if left <= right {
            for row in (top..=bottom).rev() {
                matrix[row as usize][left as usize] = num;
                num += 1;
            }
            left += 1;
        }
    }

    matrix
}
```

path/to/file
```rust
pub fn spiral_matrix(size: u32) -> Vec<Vec<u32>> {
    let mut matrix = vec![vec![0; size as usize]; size as usize];
    if size == 0 {
        return matrix;
    }

    let mut top = 0i32;
    let mut bottom = size as i32 - 1;
    let mut left = 0i32;
    let mut right = size as i32 - 1;
    let mut num = 1u32;

    while top <= bottom && left <= right {
        // Move right along the top row
        for col in left..=right {
            matrix[top as usize][col as usize] = num;
            num += 1;
        }
        top += 1;

        // Move down along the right column
        for row in top..=bottom {
            matrix[row as usize][right as usize] = num;
            num += 1;
        }
        right -= 1;

        // Move left along the bottom row
        if top <= bottom {
            for col in (left..=right).rev() {
                matrix[bottom as usize][col as usize] = num;
                num += 1;
            }
            bottom -= 1;
        }

        // Move up along the left column
        if left <= right {
            for row in (top..=bottom).rev() {
                matrix[row as usize][left as usize] = num;
                num += 1;
            }
            left += 1;
        }
    }

    matrix
}
```