bowling.py
```python
class BowlingGame:
    def __init__(self):
        self.rolls = []

    def roll(self, pins):
        if pins < 0:
            raise ValueError("pins cannot be negative")
        if pins > 10:
            raise ValueError("pins cannot be more than 10")

        rolls = self.rolls

        # Determine whether nine complete frames exist to locate the tenth frame.
        idx = 0
        frame = 0
        ready_tenth = True
        while frame < 9:
            if idx >= len(rolls):
                ready_tenth = False
                break
            if rolls[idx] == 10:
                idx += 1
            else:
                if idx + 1 >= len(rolls):
                    ready_tenth = False
                    break
                idx += 2
            frame += 1

        if not ready_tenth:
            # Still in the first nine frames; simply record the roll.
            self.rolls.append(pins)
            return

        tenth = rolls[idx:]

        if len(tenth) == 0:
            # First throw of the tenth frame.
            self.rolls.append(pins)
            return

        if len(tenth) == 1:
            first = tenth[0]
            if first == 10:
                if pins > 10:
                    raise ValueError("invalid roll")
            else:
                if first + pins > 10:
                    raise ValueError("too many pins in a frame")
            self.rolls.append(pins)
            return

        if len(tenth) == 2:
            a, b = tenth[0], tenth[1]
            is_strike = a == 10
            is_spare = a < 10 and a + b == 10

            if is_strike:
                if b == 10:
                    if pins > 10:
                        raise ValueError("invalid roll")
                else:
                    if b + pins > 10:
                        raise ValueError("too many pins in a frame")
            elif is_spare:
                if pins > 10:
                    raise ValueError("invalid roll")
            else:
                raise IndexError(
                    "cannot throw bonus with an open tenth frame"
                )
            self.rolls.append(pins)
            return

        raise ValueError("game is complete")

    def score(self):
        if len(self.rolls) < 20:
            raise ValueError("game is not complete")

        rolls = self.rolls
        total = 0
        idx = 0

        for frame in range(10):
            if idx >= len(rolls):
                raise ValueError("game is not complete")

            if frame < 9:
                first = rolls[idx]
                if first == 10:
                    # Strike: 10 plus the next two throws.
                    total += 10 + rolls[idx + 1] + rolls[idx + 2]
                    idx += 1
                else:
                    second = rolls[idx + 1]
                    if first + second == 10:
                        # Spare: 10 plus the next throw.
                        total += 10 + rolls[idx + 2]
                        idx += 2
                    else:
                        # Open frame.
                        total += first + second
                        idx += 2
            else:
                # Tenth frame: sum of all its throws.
                total += sum(rolls[idx:])
                idx = len(rolls)

        return total
```