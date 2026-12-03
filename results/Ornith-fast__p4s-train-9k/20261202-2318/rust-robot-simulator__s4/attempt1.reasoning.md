Let me write the robot simulator. I need to modify `src/lib.rs`.

The robot has a position (x, y) and a direction. It can turn right, turn left, advance, or follow a sequence of instructions.

Let me implement this.

I'll store position and direction in the Robot struct.

```rust
#[derive(PartialEq, Eq, Debug)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

pub struct Robot {
    position: (i32, i32),
    direction: Direction,
}

impl Robot {
    pub fn new(x: i32, y: i32, d: Direction) -> Self {
        Robot { position: (x, y), direction: d }
    }

    #[must_use]
    pub fn turn_right(self) -> Self {
        let direction = match self.direction {
            Direction::North => Direction::East,
            Direction::East => Direction::South,
            Direction::South => Direction::West,
            Direction::West => Direction::North,
        };
        Robot { position: self.position, direction }
    }

    #[must_use]
    pub fn turn_left(self) -> Self {
        let direction = match self.direction {
            Direction::North => Direction::West,
            Direction::West => Direction::South,
            Direction::South => Direction::East,
            Direction::East => Direction::North,
        };
        Robot { position: self.position, direction }
    }

    #[must_use]
    pub fn advance(self) -> Self {
        let (x, y) = self.position;
        let position = match self.direction {
            Direction::North => (x, y + 1),
            Direction::East => (x + 1, y),
            Direction::South => (x, y - 1),
            Direction::West => (x - 1, y),
        };
        Robot { position, direction: self.direction }
    }

    #[must_use]
    pub fn instructions(self, instructions: &str) -> Self {
        let mut robot = self;
        for c in instructions.chars() {
            robot = match c {
                'R' => robot.turn_right(),
                'L' => robot.turn_left(),
                'A' => robot.advance(),
                _ => robot,
            };
        }
        robot
    }

    pub fn position(&self) -> (i32, i32) {
        self.position
    }

    pub fn direction(&self) -> &Direction {
        &self.direction
    }
}
```

This should work. Let me verify with the example: robot starts at {7, 3} facing north, instructions "RAALAL".

- R: turn right → facing east
- A: advance → (8, 3)
- A: advance → (9, 3)
- L: turn left → facing north
- A: advance → (9, 4)
- L: turn left → facing west

Final: {9, 4} facing west. Correct!

Let me write the full file.