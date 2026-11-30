The issue is that I was trying to access `rolls[i]` before appending the current roll. I need to append the roll first, then validate against the existing rolls.

```python
class BowlingGame:
    def __init__(self):
        self.rolls = []

    def roll(self, pins):
        if pins < 0:
            raise ValueError("pins cannot be negative")

        rolls = self.rolls
        rolls.append(pins)
        n = len(rolls)

        # Validate rolls for frames 1 through 9
        frame = 0
        i = 0
        while frame < 9:
            if i == 0 or i == 2:
                if rolls[i] == 10:
                    i += 1
                    frame += 1
                else:
                    if rolls[i] + rolls[i + 1] > 10:
                        raise ValueError("too many pins for this frame")
                    return
            else:
                if rolls[i] + rolls[i + 1] > 10:
                    raise ValueError("too many pins for this frame")
                return

        # Frame 10
        if n == 1:
            if rolls[0] + pins > 10:
                raise ValueError("too many pins for tenth frame")
            return
        elif n == 2:
            if rolls[0] == 10:
                if rolls[1] == 10:
                    return
                if rolls[1] + pins > 10:
                    raise ValueError("too many pins for tenth frame")
                return
            else:
                if rolls[0] + rolls[1] == 10:
                    return
                raise ValueError("cannot throw bonus with an open tenth frame")
        else:
            raise ValueError("game is complete")

    def score(self):
        rolls = self.rolls
        if len(rolls) < 21:
            raise ValueError("game is not complete")

        score = 0
        i = 0

        for frame in range(10):
            if frame == 9:
                score += sum(rolls[i:])
                break

            if rolls[i] == 10:
                score += 10 + rolls[i + 1] + rolls[i + 2]
                i += 1
            elif rolls[i] + rolls[i + 1] == 10:
                score += 10 + rolls[i + 2]
                i += 2
            else:
                score += rolls[i] + rolls[i + 1]
                i += 2

        return score
```