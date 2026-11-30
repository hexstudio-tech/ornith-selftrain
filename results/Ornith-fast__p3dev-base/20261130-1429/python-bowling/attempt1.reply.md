Looking at this problem, I need to build a bowling scorer that:
1. Validates each roll (pins range, frame constraints, tenth-frame rules)
2. Computes the running total using strike/spare bonus logic
3. Enforces completion rules for `score()`

Let me carefully handle the frame-tracking state machine and the special tenth-frame fill-ball logic.

```python
class BowlingGame:
    def __init__(self):
        self.rolls = []

    def roll(self, pins):
        if pins < 0:
            raise ValueError("pins cannot be negative")
        if pins > 10:
            raise ValueError("pins cannot exceed 10")

        # Determine the current frame (0-9) and ball within it.
        frame = 0
        ball = 0
        for r in self.rolls:
            if frame < 9:
                if r == 10:  # strike advances to next frame
                    frame += 1
                    ball = 0
                else:
                    ball += 1
                    if ball == 2:
                        frame += 1
                        ball = 0
            # In the 10th frame we don't advance frames; validation
            # for fill balls is handled separately.

        if frame > 9:
            raise ValueError("game already complete")

        if frame < 9:
            if ball == 1:  # second ball in a regular frame
                if self.rolls[-1] + pins > 10:
                    raise ValueError("cannot knock down more pins than remain")
            # first ball: anything 0-10 is allowed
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
            return  # first ball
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
                if len(tenth) == 0:
                    return False
                if tenth[0] == 10:
                    return len(tenth) >= 3
                if len(tenth) < 2:
                    return False
                if tenth[0] + tenth[1] == 10:
                    return len(tenth) >= 3
                return len(tenth) >= 2
        return True
```

**How it works:**

- **`roll()`** validates the pin count (0–10), then walks through existing rolls to locate the current frame and ball. Regular frames reject a second throw that would exceed the remaining pins. The tenth frame delegates to `_validate_tenth`, which enforces the fill-ball rules and raises `ValueError` for an open tenth frame trying for a bonus or for invalid fill-ball configurations.

- **`score()`** only runs after `_is_complete()` confirms all 10 frames are properly finished (including the correct number of fill balls). It accumulates each frame: strikes add the next two rolls, spares add the next one, and the tenth frame simply sums its own rolls.

I used `ValueError` throughout with descriptive messages, satisfying the exception requirements.