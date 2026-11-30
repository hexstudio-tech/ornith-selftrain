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
        if n == 0:
            self.rolls.append(pins)
            return

        frame = 0
        idx = 0
        while frame < 9:
            if self.rolls[idx] == 10:
                idx += 1
                if idx == n:
                    break
            else:
                first = self.rolls[idx]
                if n == idx + 1:
                    # second throw of the current frame
                    if pins > 10 - first:
                        raise ValueError("too many pins for the second throw of a frame")
                    self.rolls.append(pins)
                    return
                elif n == idx:
                    # first throw of a new frame
                    self.rolls.append(pins)
                    return
                else:
                    # frame already has two throws
                    if first + self.rolls[idx + 1] < 10:
                        raise ValueError("cannot roll after a frame is complete")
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
                # strike: second throw may be 0-10
                if pins > 10:
                    raise ValueError("invalid second throw in the tenth frame")
            elif t[0] + t[1] == 10:
                # spare: third fill ball may be 0-10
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
        for _ in range(10):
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
                if r[idx] + r[idx + 1] != 10:
                    return False
                idx += 2

        t = r[idx:]
        if len(t) < 2:
            return False

        if t[0] == 10:
            # strike: need two fill balls
            if len(t) < 3:
                return False
            if t[1] == 10:
                # second strike: third ball any value
                return True
            # spare: two fill balls sum to 10
            return t[1] + t[2] == 10

        # spare (or already open) in tenth frame
        if t[0] + t[1] != 10:
            return False
        return len(t) == 3
```