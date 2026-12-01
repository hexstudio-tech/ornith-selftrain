Looking at the failures, my validation logic was flawed — particularly the tenth-frame handling where I incorrectly applied the "sum ≤ 10" rule to a strike's second ball, and the `_game_over`/frame-detection logic was inconsistent. Let me rewrite it cleanly with a single consistent frame-detection helper.

```python
class BowlingGame:
    def __init__(self):
        self._rolls = []

    def roll(self, pins):
        self._validate(pins)
        self._rolls.append(pins)

    def score(self):
        if not self._is_complete():
            raise ValueError("Cannot score an incomplete game")
        rolls = self._rolls
        total = 0
        i = 0
        for _ in range(10):
            if rolls[i] == 10:  # strike
                total += 10 + rolls[i + 1] + rolls[i + 2]
                i += 1
            elif rolls[i] + rolls[i + 1] == 10:  # spare
                total += 10 + rolls[i + 2]
                i += 2
            else:  # open frame
                total += rolls[i] + rolls[i + 1]
                i += 2
        return total

    # ----- helpers -----

    def _validate(self, pins):
        if pins < 0 or pins > 10:
            raise ValueError("pins must be between 0 and 10")
        rolls = self._rolls
        frame, i = self._current_frame()
        if frame < 9:
            if len(rolls) - i == 1:  # second ball of a normal frame
                if rolls[i] + pins > 10:
                    raise ValueError(
                        "two rolls in a frame cannot sum to more than 10"
                    )
        else:
            self._validate_tenth(pins)

    def _validate_tenth(self, pins):
        rolls = self._rolls
        start = self._frame_start(9)
        tenth = rolls[start:]
        if len(tenth) == 1:
            r0 = tenth[0]
            if r0 != 10 and r0 + pins > 10:
                raise ValueError(
                    "two rolls in a frame cannot sum to more than 10"
                )
        elif len(tenth) == 2:
            r0, r1 = tenth[0], tenth[1]
            if r0 == 10:
                if r1 != 10 and r1 + pins > 10:
                    raise ValueError(
                        "two rolls in a frame cannot sum to more than 10"
                    )
            elif r0 + r1 == 10:
                pass  # spare: fill ball may be 0-10 (range already checked)
            else:
                raise ValueError(
                    "cannot throw bonus with an open tenth frame"
                )
        else:
            raise ValueError("cannot roll after the game is complete")

    def _current_frame(self):
        """Return (frame_index, index_of_first_roll_of_that_frame)."""
        rolls = self._rolls
        frame = 0
        i = 0
        while frame < 9 and i < len(rolls):
            if rolls[i] == 10:
                i += 1
            elif i + 1 < len(rolls):
                i += 2
            else:
                break
            frame += 1
        return frame, i

    def _frame_start(self, frame):
        rolls = self._rolls
        start = 0
        for _ in range(frame):
            start += 1 if rolls[start] == 10 else 2
        return start

    def _is_complete(self):
        frame, _ = self._current_frame()
        if frame < 9:
            return False
        start = self._frame_start(9)
        tenth = self._rolls[start:]
        if len(tenth) < 2:
            return False
        r0, r1 = tenth[0], tenth[1]
        if r0 == 10 or r0 + r1 == 10:
            return len(tenth) >= 3
        return len(tenth) >= 2
```