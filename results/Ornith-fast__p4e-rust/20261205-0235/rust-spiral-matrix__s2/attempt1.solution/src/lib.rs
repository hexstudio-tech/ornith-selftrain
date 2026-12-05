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
