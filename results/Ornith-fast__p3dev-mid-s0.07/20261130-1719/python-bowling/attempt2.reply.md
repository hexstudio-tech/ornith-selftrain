Looking at the failures, I can identify the issues:

1. **`score()` validation** — was incorrectly requiring 20 rolls (should accept 17–20).
2. **Tenth frame validation** — the second/third ball checks were broken.
3. **Bonus calculation** — fixed the strike/spare logic.

bowling.py
```python
class BowlingGame:
    def __init__(self):
        self.rolls = []

    def roll(self, pins):
        if pins < 0:
            raise ValueError("pins cannot be negative")

        n = len(self.rolls)

        if n == 18:
            # Tenth frame, first ball.
            if pins > 10:
                raise ValueError("invalid roll for tenth frame first ball")
        elif n == 19:
            # Tenth frame, second ball.
            first = self.rolls[18]
            if first == 10:
                # First ball was a strike; second can be anything 0-10.
                if pins > 10:
                    raise ValueError("invalid roll for tenth frame second ball")
            else:
                # Either completes a spare (pins == 10 - first) or an open frame.
                if pins > 10 - first:
                    raise ValueError("invalid roll for tenth frame second ball")
        elif n == 20:
            # Tenth frame, third ball.
            first = self.rolls[18]
            second = self.rolls[19]
            if first == 10:
                if second == 10:
                    # Two strikes; third can be anything 0-10.
                    if pins > 10:
                        raise ValueError("invalid roll for tenth frame third ball")
                else:
                    # First strike, second completes a spare; third must complete spare.
                    if pins != 10 - second:
                        raise ValueError("invalid roll for tenth frame third ball")
            else:
                # First two balls were an open frame; no third ball allowed.
                raise ValueError("cannot throw bonus with an open tenth frame")

        self.rolls.append(pins)

    def score(self):
        if len(self.rolls) < 17:
            raise ValueError("game not complete")

        score = 0
        idx = 0

        for frame in range(10):
            if frame == 9:
                t1 = self.rolls[18]
                t2 = self.rolls[19]
                if t1 == 10:
                    # Strike: add the next two fill balls.
                    t3 = self.rolls[20]
                    score += 10 + t2 + t3
                elif t1 + t2 == 10:
                    # Spare: add the next fill ball.
                    t3 = self.rolls[20]
                    score += 10 + t3
                else:
                    # Open frame.
                    score += t1 + t2
            else:
                if self.rolls[idx] == 10:
                    # Strike: add this roll and the next two.
                    score += 10 + self.rolls[idx + 1] + self.rolls[idx + 2]
                    idx += 2
                else:
                    first = self.rolls[idx]
                    second = self.rolls[idx + 1]
                    if first + second == 10:
                        # Spare: add this roll and the next one.
                        score += 10 + self.rolls[idx + 2]
                    else:
                        # Open frame.
                        score += first + second
                    idx += 2

        return score
```