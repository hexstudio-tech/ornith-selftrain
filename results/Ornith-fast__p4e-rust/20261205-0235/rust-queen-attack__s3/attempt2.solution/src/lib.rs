#[derive(Debug, PartialEq, Eq)]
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

        (same_rank || same_file || same_diagonal) && self.position != other.position
    }
}
