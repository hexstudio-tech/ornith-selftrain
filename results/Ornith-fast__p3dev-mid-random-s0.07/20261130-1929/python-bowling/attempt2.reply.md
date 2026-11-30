I'll analyze the failures. The issues are in how `_pins_standing()` handles the tenth frame's fill balls, and the validation of bonus rolls. Let me rewrite the logic to correctly track pins standing in all tenth-frame scenarios.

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

        pins_standing = self._pins_standing()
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
        i = 0
        frame = 1

        # Frames 1-9: each is at most two rolls.
        while frame < 10:
            if i >= len(rolls):
                return 10  # waiting for first roll of this frame
            if rolls[i] == 10:  # strike, frame finished with one roll
                i += 1
                frame += 1
                continue
            if i + 1 >= len(rolls):
                return 10 - rolls[i]  # waiting for second roll of this frame
            i += 2
            frame += 1

        # Tenth frame: fill balls reset to a full rack of 10 pins.
        tenth = rolls[i:]
        n = len(tenth)
        if n == 1:
            if tenth[0] == 10:
                return 10  # first fill ball after a strike
            return 10 - tenth[0]  # waiting for second roll
        if n == 2:
            if tenth[0] == 10:  # strike in tenth frame
                if tenth[1] == 10:
                    return 10  # second fill ball after another strike
                return 10 - tenth[1]  # third roll after strike + non-strike
            if tenth[0] + tenth[1] == 10:  # spare in tenth frame
                return 10  # fill ball after a spare
            return 10 - tenth[0]  # waiting for second roll of an open frame
        return 10  # third roll already placed (should not be reached pre-completion)
```

**What changed:**

1. **`_pins_standing()` for the tenth frame** now correctly distinguishes all cases:
   - After a strike in the tenth frame, the second fill ball has 10 pins (fresh rack).
   - If that fill ball is *not* a strike, the third roll only has `10 - first_fill` pins available (this is what caught the failing tests — previously it blindly returned 10).
   - After a spare, the fill ball has 10 pins.

2. **`roll()`** now calls `_pins_standing()` (which returns just the pins count) and validates against it, so invalid bonus rolls (e.g., knocking down more than are standing) raise `ValueError` with a meaningful message.

This fixes all three failing tests: consecutive spares, the strike-followed-by-non-strike tenth frame, and the "cannot score more than 10 points" bonus case.