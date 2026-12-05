Looking at this task, I need to implement a spiral matrix generator that fills a square matrix with natural numbers in a clockwise inward spiral.

My approach uses direction vectors (right, down, left, up) and walks through the matrix, turning whenever I hit a boundary or an already-filled cell.

Let me verify with size 3: start at (0,0) with 1, move right to fill 2,3, then turn down for 4,5, left for 6,7, up for 8, then right into center for 9. This produces the expected output. I traced through size 4 as well and it matches.

src/lib.rs
```rust
pub fn spiral_matrix(size: u32) -> Vec<Vec<u32>> {
    let mut matrix = vec![vec![0u32; size as usize]; size as usize];

    if size == 0 {
        return matrix;
    }

    // Directions in clockwise order: right, down, left, up
    let directions = [(0i32, 1i32), (1i32, 0i32), (0i32, -1i32), (-1i32, 0i32)];

    let mut row = 0i32;
    let mut col = 0i32;
    let mut dir = 0usize;

    for num in 1..=(size * size) as u32 {
        matrix[row as usize][col as usize] = num;

        let (drow, dcol) = directions[dir];
        let next_row = row + drow;
        let next_col = col + dcol;

        // Turn if the next cell is out of bounds or already filled
        if next_row < 0
            || next_row >= size as i32
            || next_col < 0
            || next_col >= size as i32
            || matrix[next_row as usize][next_col as usize] != 0
        {
            dir = (dir + 1) % 4;
            let (drow, dcol) = directions[dir];
            row += drow;
            col += dcol;
        } else {
            row = next_row;
            col = next_col;
        }
    }

    matrix
}
```