bowling.py
```python
class BowlingGame:
    """Score a game of bowling.

    Rolls are recorded as a flat list of pins knocked down.  Scoring walks
    through the ten frames, applying the strike / spare / open-frame rules,
    and validates each roll against the rules as it arrives.
    """

    def __init__(self):
        self.rolls = []

    def roll(self, pins):
        if not isinstance(pins, int) or isinstance(pins, bool):
            raise ValueError("pins must be an integer")
        if pins < 0 or pins > 10:
            raise ValueError("pins must be between 0 and 10")
        if self._is_game_over():
            raise IndexError("game is already complete")
        self._validate(pins)
        self.rolls.append(pins)

    def score(self):
        if not self._is_game_over():
            raise IndexError("cannot score a game that is not complete")

        total = 0
        idx = 0
        for frame in range(10):
            if self.rolls[idx] == 10:  # strike
                total += 10 + self.rolls[idx + 1] + self.rolls[idx + 2]
                idx += 1
            elif self.rolls[idx] + self.rolls[idx + 1] == 10:  # spare
                total += 10 + self.rolls[idx + 2]
                idx += 2
            else:  # open frame
                total += self.rolls[idx] + self.rolls[idx + 1]
                idx += 2
        return total

    def _validate(self, pins):
        """Check that `pins` is a legal throw given the rolls so far."""
        rolls = self.rolls
        idx = 0

        # Frames 1-9
        for _ in range(9):
            if idx >= len(rolls):
                return  # first ball of the current frame
            if rolls[idx] == 10:
                idx += 1  # strike uses one ball
                continue
            if idx + 1 >= len(rolls):
                # second ball of the frame
                if pins > 10 - rolls[idx]:
                    raise ValueError("too many pins for this throw")
                return
            idx += 2  # frame already complete

        # Tenth frame
        tenth = rolls[idx:]
        if len(tenth) == 0:
            return
        if len(tenth) == 1:
            if tenth[0] != 10 and pins > 10 - tenth[0]:
                raise ValueError("too many pins for this throw")
            return
        if len(tenth) == 2:
            if tenth[0] != 10:
                if tenth[1] != 10 and pins > 10 - tenth[1]:
                    raise ValueError("too many pins for this throw")
                return
            if tenth[1] != 10 and pins > 10 - tenth[1]:
                raise ValueError("too many pins for this throw")
            return
        # Already three fill balls -> a fourth throw is impossible
        raise ValueError("invalid fill balls")

    def _is_game_over(self):
        rolls = self.rolls
        if not rolls:
            return False
        idx = 0
        for _ in range(9):
            if idx >= len(rolls):
                return False
            if rolls[idx] == 10:
                idx += 1
            else:
                if idx + 1 >= len(rolls):
                    return False
                idx += 2
        tenth = rolls[idx:]
        if not tenth:
            return False
        if tenth[0] == 10:  # strike needs two fill balls
            return len(tenth) >= 3
        if len(tenth) < 2:
            return False
        if tenth[0] + tenth[1] == 10:  # spare needs one fill ball
            return len(tenth) >= 3
        return len(tenth) >= 2  # open frame
```