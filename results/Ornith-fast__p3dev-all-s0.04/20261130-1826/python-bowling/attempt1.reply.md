## Approach

I'll implement a `BowlingGame` class that:
1. Stores rolls in a list
2. Validates each roll as it comes in (checking pin counts, frame boundaries, and tenth-frame rules)
3. Computes the score by walking through frames, applying strike/spare/open logic

```python
class BowlingGame:
    def __init__(self):
        self.rolls = []

    def roll(self, pins):
        if pins < 0:
            raise ValueError("pins cannot be negative")

        rolls = self.rolls

        # Validate and append rolls for frames 1 through 9
        frame = 0
        i = 0
        while frame < 9:
            if i == 0 or i == 2:
                if rolls[i] == 10:
                    i += 1
                    frame += 1
                else:
                    if rolls[i] + pins > 10:
                        raise ValueError("too many pins for this frame")
                    rolls.append(pins)
                    return
            else:
                if rolls[i] + pins > 10:
                    raise ValueError("too many pins for this frame")
                rolls.append(pins)
                return

        # Frame 10
        n = len(rolls)
        if n == 0:
            rolls.append(pins)
            return
        elif n == 1:
            if rolls[0] + pins > 10:
                raise ValueError("too many pins for tenth frame")
            rolls.append(pins)
            return
        elif n == 2:
            if rolls[0] == 10:
                if rolls[1] == 10:
                    rolls.append(pins)
                    return
                if rolls[1] + pins > 10:
                    raise ValueError("too many pins for tenth frame")
                rolls.append(pins)
                return
            else:
                if rolls[0] + rolls[1] == 10:
                    rolls.append(pins)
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