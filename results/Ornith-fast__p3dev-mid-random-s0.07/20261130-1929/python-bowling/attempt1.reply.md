# Bowling Game Scorer

I'll implement a complete bowling scorer that validates each roll against the rules and computes the total score using the standard strike/spare bonus logic.

bowling.py
```python
class BowlingGame:
    def __init__(self):
        # Store every individual roll (pins knocked down).
        self.rolls = []

    def roll(self, pins):
        if pins < 0:
            raise ValueError("pins cannot be negative")
        if pins > 10:
            raise ValueError("cannot knock down more than 10 pins")
        if self._is_complete():
            raise ValueError("game is already complete; no more rolls allowed")

        _, pins_standing = self._pins_standing()
        if pins > pins_standing:
            raise ValueError(
                "cannot knock down more pins than are standing "
                f"({pins} > {pins_standing})"
            )

        self.rolls.append(pins)

    def score(self):
        if not self._is_complete():
            raise ValueError("cannot score a game that is not complete")

        rolls = self.rolls
        total = 0
        i = 0

        for _ in range(10):
            if rolls[i] == 10:  # strike
                total += 10 + rolls[i + 1] + rolls[i + 2]
                i += 1
            else:  # open frame or spare
                frame_score = rolls[i] + rolls[i + 1]
                if frame_score == 10:  # spare
                    total += 10 + rolls[i + 2]
                else:  # open frame
                    total += frame_score
                i += 2

        return total

    def _is_complete(self):
        rolls = self.rolls
        i = 0

        # Frames 1-9 must each be finished.
        for _ in range(9):
            if i >= len(rolls):
                return False
            if rolls[i] == 10:  # strike ends the frame after one roll
                i += 1
            else:
                if i + 1 >= len(rolls):
                    return False
                i += 2

        # Handle the special tenth frame.
        tenth = rolls[i:]
        if len(tenth) == 0:
            return False
        if tenth[0] == 10:  # strike -> needs two fill balls
            return len(tenth) >= 3
        if len(tenth) < 2:
            return False
        if tenth[0] + tenth[1] == 10:  # spare -> needs one fill ball
            return len(tenth) >= 3
        return len(tenth) >= 2  # open frame -> two rolls

    def _pins_standing(self):
        rolls = self.rolls
        frame = 1
        i = 0

        while frame < 10:
            if i >= len(rolls):
                return frame, 10
            if rolls[i] == 10:  # strike, move to next frame
                i += 1
                frame += 1
            else:
                # Second throw (or first fill ball) in the current frame.
                return frame, 10 - rolls[i]

        # Tenth frame logic: fill balls reset to a full rack of 10 pins.
        tenth = rolls[i:]
        if len(tenth) == 0:
            return 10, 10
        if len(tenth) == 1:
            return 10, 10 if tenth[0] == 10 else 10 - tenth[0]
        if tenth[0] == 10 or tenth[0] + tenth[1] == 10:
            return 10, 10  # fill ball after a strike or spare
        return 10, 10 - tenth[0]
```

**Key design points:**

- **`roll(pins)`** validates that `pins` is within `0..10`, that the game isn't already over, and that you can't topple more pins than are standing (this catches invalid second throws and invalid fill balls).
- **`score()`** walks through the 10 frames, adding the bonus pins for strikes (`+next two rolls`) and spares (`+next roll`), and only works on a fully completed game.
- **`_is_complete()`** enforces the tenth-frame rules: an open tenth frame needs 2 rolls, a spare/strike needs 3 (with fill balls), and fill balls never generate additional fill balls.
- **`_pins_standing()`** resets to 10 pins for each fill ball in the tenth frame, matching real bowling behavior.