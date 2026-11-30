Let me write a bowling game implementation.

I'll create the `BowlingGame` class with proper logic.

Let me think through the algorithm:

```python
class BowlingGame:
    def __init__(self):
        self.rolls = []

    def roll(self, pins):
        if pins < 0:
            raise ValueError("pins cannot be negative")
        if sum(self.rolls) + pins > 10 and not self._is_last_frame_start():
            raise ValueError("too many pins for a frame")
        self.rolls.append(pins)

    def score(self):
        score = 0
        roll_index = 0
        for frame in range(10):
            if frame == 9:
                # handle tenth frame
                ...
```

Let me think more carefully.

I'll track rolls as a list of integers.

For scoring, I iterate through frames.

Let me write helper methods.

```python
class BowlingGame:
    def __init__(self):
        self.rolls = []

    def roll(self, pins):
        if pins < 0:
            raise ValueError("pins cannot be negative")
        if len(self.rolls) == 19:
            # tenth frame - validate
            self._validate_last(pins)
        elif len(self.rolls) > 0:
            last = self.rolls[-1]
            if last + pins > 10:
                raise ValueError("too many pins for a frame")
        self.rolls.append(pins)
```

Actually let me write a cleaner version.

```python
class BowlingGame:
    def __init__(self):
        self.rolls = []

    def roll(self, pins):
        if pins < 0:
            raise ValueError("pins cannot be negative")
        if len(self.rolls) > 0:
            last = self.rolls[-1]
            # Determine current frame
            if len(self.rolls) == 18:
                # tenth frame first ball
                if pins > 10:
                    raise ValueError("invalid roll")
            elif len(self.rolls) == 19:
                # tenth frame second ball
                ...
            elif len(self.rolls) == 20:
                # tenth frame third ball
                ...
            else:
                if last + pins > 10:
                    raise ValueError("too many pins")
        self.rolls.append(pins)
```

This is getting complex. Let me write a robust version.

I'll use a cleaner approach with a helper to compute score.

Let me finalize.

```python
class BowlingGame:
    def __init__(self):
        self.rolls = []

    def roll(self, pins):
        if pins < 0:
            raise ValueError("pins cannot be negative")
        if len(self.rolls) == 18:
            if pins > 10:
                raise ValueError("invalid roll for tenth frame first ball")
        elif len(self.rolls) == 19:
            self._validate_tenth_second(pins)
        elif len(self.rolls) == 20:
            self._validate_tenth_third(pins)
        else:
            if self.rolls[-1] + pins > 10:
                raise ValueError("too many pins in a frame")
        self.rolls.append(pins)
```

For tenth frame validation:

First ball: any 0-10.

Second ball:
- If first ball is a strike (10): second can be 0-10.
- If first ball is not strike: second = 10 - first (to make spare), or if first < 10 and second makes less than 10 (open). So second can be 0 to (10 - first).

Third ball (only if strike+strike or strike+spare):
- If two strikes: third can be 0-10.
- If strike then spare: third = 10 - second.

Let me code validation.

Actually let me write it all out.

For score:

```python
    def score(self):
        if len(self.rolls) < 20:
            raise ValueError("game not complete")
        score = 0
        idx = 0
        for frame in range(10):
            if frame == 9:
                # tenth frame
                ...
            else:
                if self.rolls[idx] == 10:
                    # strike
                    score += 10 + self.rolls[idx+1] + self.rolls[idx+2]
                    idx += 2
                else:
                    first = self.rolls[idx]
                    second = self.rolls[idx+1]
                    if first + second == 10:
                        # spare
                        score += 10 + self.rolls[idx+2]
                        idx += 2
                    else:
                        score += first + second
                        idx += 2
```

Tenth frame handling:

```python
        # tenth frame
        t1 = self.rolls[18]
        t2 = self.rolls[19]
        if t1 == 10:
            # strike, need t2 and t3
            if len(self.rolls) < 21:
                raise ValueError("game not complete")
            t3 = self.rolls[20]
            score += 10 + t2 + t3
        else:
            if t1 + t2 == 10:
                # spare, need t3
                if len(self.rolls) < 21:
                    raise ValueError("game not complete")
                t3 = self.rolls[20]
                score += 10 + t3
            else:
                score += t1 + t2
```

Let me put it all together and finalize.