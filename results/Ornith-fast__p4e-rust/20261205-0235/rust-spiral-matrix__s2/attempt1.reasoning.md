Let me implement the spiral matrix function in Rust.

The task is to create a square matrix of a given size, filled with natural numbers starting from 1 in the top-left corner, increasing in an inward, clockwise spiral order.

Let me think about the algorithm:
- We have a matrix of size `size` x `size`.
- We start at position (0, 0) with value 1.
- We move right, then down, then left, then up, spiraling inward.

Let me implement this using direction vectors.

```rust
pub fn spiral_matrix(size: u32) -> Vec<Vec<u32>> {
    let mut matrix = vec![vec![0u32; size as usize]; size as usize];
    
    if size == 0 {
        return matrix;
    }
    
    // Directions: right, down, left, up
    let directions = [(0i32, 1i32), (1i32, 0i32), (0i32, -1i32), (-1i32, 0i32)];
    
    let mut row = 0i32;
    let mut col = 0i32;
    let mut dir = 0usize;
    
    for num in 1..=(size * size) as u32 {
        matrix[row as usize][col as usize] = num;
        
        // Calculate next position
        let (drow, dcol) = directions[dir];
        let next_row = row + drow;
        let next_col = col + dcol;
        
        // Check if we need to turn
        if next_row < 0 || next_row >= size as i32 || 
           next_col < 0 || next_col >= size as i32 || 
           matrix[next_row as usize][next_col as usize] != 0 {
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

Let me trace through size 3:
- matrix is 3x3, all zeros.
- row=0, col=0, dir=0 (right)
- num=1: matrix[0][0]=1. next=(0,1). Valid. row=0, col=1.
- num=2: matrix[0][1]=2. next=(0,2). Valid. row=0, col=2.
- num=3: matrix[0][2]=3. next=(0,3). col=3 >= 3. Turn to dir=1 (down). row=1, col=2.
- num=4: matrix[1][2]=4. next=(2,2). Valid. row=2, col=2.
- num=5: matrix[2][2]=5. next=(3,2). row=3 >= 3. Turn to dir=2 (left). row=2, col=1.
- num=6: matrix[2][1]=6. next=(2,0). Valid. row=2, col=0.
- num=7: matrix[2][0]=7. next=(2,-1). col=-1 < 0. Turn to dir=3 (up). row=1, col=0.
- num=8: matrix[1][0]=8. next=(0,0). matrix[0][0]=1 != 0. Turn to dir=0 (right). row=1, col=1.
- num=9: matrix[1][1]=9. next=(1,2). matrix[1][2]=4 != 0. Turn to dir=1 (down). row=2, col=1. But we're done.

Result:
```
1 2 3
8 9 4
7 6 5
```

Correct!

Let me verify size 4:
- matrix is 4x4.
- row=0, col=0, dir=0.
- num=1: matrix[0][0]=1. next=(0,1). Valid. col=1.
- num=2: matrix[0][1]=2. next=(0,2). Valid. col=2.
- num=3: matrix[0][2]=3. next=(0,3). Valid. col=3.
- num=4: matrix[0][3]=4. next=(0,4). col=4>=4. Turn dir=1. row=1, col=3.
- num=5: matrix[1][3]=5. next=(2,3). Valid. row=2.
- num=6: matrix[2][3]=6. next=(3,3). Valid. row=3.
- num=7: matrix[3][3]=7. next=(4,3). row=4>=4. Turn dir=2. row=3, col=2.
- num=8: matrix[3][2]=8. next=(3,1). Valid. col=1.
- num=9: matrix[3][1]=9. next=(3,0). Valid. col=0.
- num=10: matrix[3][0]=10. next=(3,-1). col=-1<0. Turn dir=3. row=2, col=0.
- num=11: matrix[2][0]=11. next=(1,0). Valid. row=1.
- num=12: matrix[1][0]=12. next=(0,0). matrix[0][0]=1!=0. Turn dir=0. row=1, col=1.
- num=13: matrix[1][1]=13. next=(1,2). Valid. col=2.
- num=14: matrix[1][2]=14. next=(1,3). matrix[1][3]=4!=0. Turn dir=1. row=2, col=2.
- num=15: matrix[2][2]=15. next=(3,2). matrix[3][2]=8!=0. Turn dir=2. row=2, col=1.
- num=16: matrix[2][1]=16. next=(2,0). matrix[2][0]=11!=0. Turn dir=3. row=1, col=1. Done.

Result:
```
 1  2  3 4
12 13 14 5
11 16 15 6
10  9  8 7
```

Correct!

The implementation looks good. Let me also handle size=0 which returns an empty matrix.

Let me finalize the code.