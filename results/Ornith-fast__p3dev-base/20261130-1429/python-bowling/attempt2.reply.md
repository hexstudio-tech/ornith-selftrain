Looking at the failures, the issue is in how the tenth frame's completion is validated. The test expects that after a strike in the tenth frame, the game is only complete after **three** rolls, and calling `score()` on an incomplete tenth frame must raise. My `_is_complete()` logic for the tenth frame was returning incorrect results in some paths, and the validation needed to be more robust.

Let me rewrite the solution with clearer, correct tenth-frame handling:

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

        frame = 0
        ball = 0
        for r in self.rolls:
            if frame < 9:
                if r == 10:
                    frame += 1
                    ball = 0
                else:
                    ball += 1
                    if ball == 2:
                        frame += 1
                        ball = 0

        if frame > 9:
            raise ValueError("game already complete")

        if frame < 9:
            if ball == 1:  # second ball in a regular frame
                if self.rolls[-1] + pins > 10:
                    raise ValueError("cannot knock down more pins than remain")
        else:
            self._validate_tenth(pins)

        self.rolls.append(pins)

    def _tenth_start(self):
        idx = 0
        for _ in range(9):
            if self.rolls[idx] == 10:
                idx += 1
            else:
                idx += 2
        return idx

    def _validate_tenth(self, pins):
        start = self._tenth_start()
        t = self.rolls[start:]
        n = len(t)
        if n == 0:
            return
        if n == 1:
            if t[0] == 10:
                return  # second ball after a strike
            if pins > 10 - t[0]:
                raise ValueError("cannot knock down more pins than remain")
            return
        if n == 2:
            if t[0] == 10:
                return  # third ball after a strike
            if t[0] + t[1] == 10:
                return  # third ball after a spare
            raise ValueError("cannot throw bonus with an open tenth frame")
        raise ValueError("invalid fill balls")

    def score(self):
        if not self._is_complete():
            raise ValueError("score cannot be called until game is complete")

        total = 0
        idx = 0
        for frame in range(10):
            if frame == 9:
                total += sum(self.rolls[idx:])
                break
            if self.rolls[idx] == 10:  # strike
                total += 10 + self.rolls[idx + 1] + self.rolls[idx + 2]
                idx += 1
            else:
                frame_sum = self.rolls[idx] + self.rolls[idx + 1]
                if frame_sum == 10:  # spare
                    total += 10 + self.rolls[idx + 2]
                else:
                    total += frame_sum
                idx += 2
        return total

    def _is_complete(self):
        idx = 0
        for frame in range(10):
            if idx >= len(self.rolls):
                return False
            if frame < 9:
                if self.rolls[idx] == 10:
                    idx += 1
                else:
                    if idx + 1 >= len(self.rolls):
                        return False
                    idx += 2
            else:
                tenth = self.rolls[idx:]
                if not tenth:
                    return False
                if tenth[0] == 10:  # strike: needs 3 rolls
                    if len(tenth) < 3:
                        return False
                    return tenth[1] == 10 or tenth[1] + tenth[2] <= 10
                if len(tenth) < 2:
                    return False
                if tenth[0] + tenth[1] == 10:  # spare: needs 3 rolls
                    return len(tenth) >= 3
                return len(tenth) >= 2  # open frame: needs 2 rolls
        return True
```