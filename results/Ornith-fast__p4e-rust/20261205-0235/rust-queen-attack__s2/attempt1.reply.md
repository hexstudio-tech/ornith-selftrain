# Analysis

I need to implement two structs:
- `ChessPosition` — validates that both rank and file are within the 8×8 board (0..=7), returning `None` if invalid.
- `Queen` — stores a position and determines if it can attack another queen (same rank, same file, or same diagonal).

For the diagonal check, two positions share a diagonal when the absolute difference of their ranks equals the absolute difference of their files.

# Solution

src/lib.rs
```rust
#[derive(Debug)]
pub struct ChessPosition {
    rank: i32,
    file: i32,
}

#[derive(Debug)]
pub struct Queen {
    position: ChessPosition,
}

impl ChessPosition {
    pub fn new(rank: i32, file: i32) -> Option<Self> {
        if (0..8).contains(&rank) && (0..8).contains(&file) {
            Some(ChessPosition { rank, file })
        } else {
            None
        }
    }
}

impl Queen {
    pub fn new(position: ChessPosition) -> Self {
        Queen { position }
    }

    pub fn can_attack(&self, other: &Queen) -> bool {
        let same_rank = self.position.rank == other.position.rank;
        let same_file = self.position.file == other.position.file;
        let same_diagonal = (self.position.rank - other.position.rank).abs()
            == (self.position.file - other.position.file).abs();
        same_rank || same_file || same_diagonal
    }
}
```

The `Cargo.toml` file requires no changes since all logic can be implemented with the standard library.