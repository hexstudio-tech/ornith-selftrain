Looking at this task, I need to implement a spiral matrix generator. I'll use a direction-based approach where I move right, down, left, up, turning clockwise whenever I hit a boundary or an already-filled cell.

Let me trace through the algorithm for size 3 to verify:
- Start at (0,0) going right, place 1,2,3
- Turn down, place 4,5
- Turn left, place 6,7
- Turn up, place 8
- Turn right, place 9 in center

Result:
```
1 2 3
8 9 4
7 6 5
```

This matches the expected output.

src/lib.rs
```rust
pub fn spiral_matrix(size: u32) -> Vec<Vec<u32>> {
    let mut matrix = vec![vec![0u32; size as usize]; size as usize];

    // Directions: right, down, left, up
    let directions = [(0, 1), (1, 0), (0, -1), (-1, 0)];
    let mut dir = 0usize;

    let mut x = 0i32;
    let mut y = 0i32;

    for value in 1..=(size * size) {
        matrix[x as usize][y as usize] = value;

        // Calculate next position in the current direction
        let (dx, dy) = directions[dir];
        let nx = x + dx;
        let ny = y + dy;

        // If next position is out of bounds or already filled, turn clockwise
        if nx < 0 || nx >= size as i32 || ny < 0 || ny >= size as i32
            || matrix[nx as usize][ny as usize] != 0
        {
            dir = (dir + 1) % 4;
        }

        // Move to next position
        let (ndx, ndy) = directions[dir];
        x += ndx;
        y += ndy;
    }

    matrix
}
```