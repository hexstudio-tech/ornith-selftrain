The bug was in two places:

1. In `roll`, the check for a completed open frame used `< 10` instead of `> 10`, causing valid rolls to be rejected.
2. In `score`, the tenth frame must be summed directly (not treated as a normal frame), and `_is_complete` must advance through frames 1–9 without prematurely returning.

bowling.py
```python
class BowlingGame:
    def __init__(self):
        self.rolls = []

    def roll(self, pins):
        if pins < 0:
            raise ValueError("pins cannot be negative")
        if pins > 10:
            raise ValueError("pins cannot exceed 10")

        n = len(self.rolls)
        frame = 0
        idx = 0

        while frame < 9:
            if self.rolls[idx] == 10:
                # strike: only one throw used for this frame
                idx += 1
            else:
                if n == idx + 1:
                    # first throw of the current frame already recorded
                    if pins > 10 - self.rolls[idx]:
                        raise ValueError("too many pins for the second throw of a frame")
                    self.rolls.append(pins)
                    return
                # two throws already recorded for this frame
                if self.rolls[idx] + self.rolls[idx + 1] > 10:
                    raise ValueError("too many pins for a frame")
                idx += 2
            frame += 1

        # Tenth frame
        t = self.rolls[9:]

        if len(t) == 1:
            if t[0] == 10:
                if pins > 10:
                    raise ValueError("invalid second throw in the tenth frame")
            else:
                if pins > 10 - t[0]:
                    raise ValueError("invalid second throw in the tenth frame")
            self.rolls.append(pins)
            return

        if len(t) == 2:
            if t[0] == 10:
                if pins > 10:
                    raise ValueError("invalid second throw in the tenth frame")
            elif t[0] + t[1] == 10:
                if pins > 10:
                    raise ValueError("invalid third throw in the tenth frame")
            else:
                raise ValueError("game is complete")
            self.rolls.append(pins)
            return

        raise ValueError("game is complete")

    def score(self):
        if not self._is_complete():
            raise ValueError("score is not available until the game is complete")

        total = 0
        idx = 0
        for _ in range(9):
            if self.rolls[idx] == 10:
                # strike
                total += 10 + self.rolls[idx + 1] + self.rolls[idx + 2]
                idx += 1
            elif self.rolls[idx] + self.rolls[idx + 1] == 10:
                # spare
                total += 10 + self.rolls[idx + 2]
                idx += 2
            else:
                # open frame
                total += self.rolls[idx] + self.rolls[idx + 1]
                idx += 2

        # tenth frame: sum of all pins (including fill balls)
        total += sum(self.rolls[18:])
        return total

    def _is_complete(self):
        r = self.rolls
        if len(r) < 10:
            return False

        idx = 0
        for _ in range(9):
            if r[idx] == 10:
                idx += 1
            else:
                idx += 2

        t = r[idx:]
        if len(t) < 2:
            return False

        if t[0] == 10:
            if len(t) < 3:
                return False
            if t[1] == 10:
                return True
            return t[1] + t[2] == 10

        if t[0] + t[1] != 10:
            return False
        return len(t) == 3
```