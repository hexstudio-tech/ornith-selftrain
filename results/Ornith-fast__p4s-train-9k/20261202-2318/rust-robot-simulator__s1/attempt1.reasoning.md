Let me write the robot simulator. I need to modify `src/lib.rs`.

The robot has position (x, y) and direction. I need to store these in the Robot struct.

Let me implement:
- `new` creates a robot at position with direction
- `turn_right` rotates direction clockwise
- `turn_left` rotates direction counterclockwise
- `advance` moves in current direction
- `instructions` applies a sequence
- `position` returns (x, y)
- `direction` returns &Direction

Let me write the code.