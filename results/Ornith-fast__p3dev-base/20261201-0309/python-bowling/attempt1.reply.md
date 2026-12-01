```python
class BowlingGame:
    def __init__(self):
        self._rolls = []

    def roll(self, pins):
        if pins < 0 or pins > 10:
            raise ValueError("pins must be between 0 and 10")
        if self._game_over():
            raise ValueError("cannot roll after the game is complete")
        self._validate_last_roll(pins)
        self._rolls.append(pins)

    def score(self):
        if not self._game_over():
            raise ValueError("cannot score an incomplete game")
        total = 0
        idx = 0
        for _ in range(10):
            if self._rolls[idx] == 10:  # strike
                total += 10 + self._rolls[idx + 1] + self._rolls[idx + 2]
                idx += 1
            elif self._rolls[idx] + self._rolls[idx + 1] == 10:  # spare
                total += 10 + self._rolls[idx + 2]
                idx += 2
            else:  # open frame
                total += self._rolls[idx] + self._rolls[idx + 1]
                idx += 2
        return total

    def _frame_count_and_start(self):
        """Return (complete_frame_index, start_index) of the current frame."""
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

    def _game_over(self):
        rolls = self._rolls
        frame, start = self._frame_count_and_start()
        if frame < 9:
            return False
        tenth = rolls[start:]
        if len(tenth) < 2:
            return False
        r0, r1 = tenth[0], tenth[1]
        if r0 == 10 or r0 + r1 == 10:
            return len(tenth) >= 3
        return len(tenth) >= 2

    def _validate_last_roll(self, pins):
        rolls = self._rolls
        frame, start = self._frame_count_and_start()

        if frame < 9:
            frame_rolls = rolls[start:]
            if len(frame_rolls) == 1:
                if rolls[start] + pins > 10:
                    raise ValueError(
                        "two rolls in a frame cannot sum to more than 10"
                    )
            return

        # tenth frame
        tenth = rolls[start:]
        if len(tenth) == 1:
            if tenth[0] + pins > 10:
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
                if pins > 10:
                    raise ValueError("pins must be between 0 and 10")
            else:
                raise ValueError(
                    "cannot throw bonus with an open tenth frame"
                )
        else:
            raise ValueError("invalid fill balls")
```