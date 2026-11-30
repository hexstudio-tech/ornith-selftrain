Let me write a complete solution for the bowling game.

I need to implement:
- `__init__`: initialize state
- `roll(pins)`: record a roll, validate
- `score()`: compute total

Let me think about the implementation.

I'll track the rolls as a list. Then validate and score.

```python
class BowlingGame:
    def __init__(self):
        self.rolls = []

    def roll(self, pins):
        if pins < 0:
            raise ValueError("pins cannot be negative")
        if pins > 10:
            raise ValueError("pins cannot exceed 10")
        
        # Validate based on frame position
        frame = 0
        pin_index = 0
        while frame < 9:
            if self.rolls[pin_index] == 10:
                # strike, next frame
                pin_index += 1
            else:
                # first throw of frame
                first = self.rolls[pin_index]
                # check remaining pins for first throw
                if pin_index == 0:
                    remaining = 10
                else:
                    # sum of previous throws in this frame
                    frame_start = pin_index - 1 if self.rolls[pin_index - 1] == 10 else pin_index - 2
                    ...
```

Actually, let me do a cleaner approach. I'll compute the current state by examining rolls.

Let me write a helper to determine the current frame and whether we're on first or second throw.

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

        # Determine current frame
        frame = 0
        idx = 0
        while frame < 9:
            if self.rolls[idx] == 10:
                # strike in this frame, move to next frame
                idx += 1
                frame += 1
            else:
                first = self.rolls[idx]
                remaining = 10 - first
                if pins > remaining:
                    raise ValueError(...)
                self.rolls.append(pins)
                return

        # Tenth frame
        ...
```

Wait, I need to be careful. Let me restructure.

For frames 1-9:
- Track frame number and current index.
- For each frame, if first throw is 10 (strike), advance to next frame.
- Otherwise, check that second throw <= remaining pins.

For the tenth frame, it's more complex.

Let me write the full validation.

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
        # Process frames 1-9
        while frame < 9:
            if self.rolls[idx] == 10:
                # strike
                idx += 1
                frame += 1
            else:
                first = self.rolls[idx]
                if n == idx + 1:
                    # second throw of frame
                    if pins > 10 - first:
                        raise ValueError("too many pins for second throw")
                    self.rolls.append(pins)
                    return
                else:
                    # first throw already exists
                    self.rolls.append(pins)
                    return

        # Tenth frame logic
        t = self.rolls[9:]  # rolls in tenth frame
        ...
```

Now for the tenth frame. The tenth frame rolls are self.rolls[9:].

Cases:
- If no fill balls yet: first or second throw.
- If one fill ball.
- If two fill balls.

Let me think.

Tenth frame rolls list `t`.

Case 1: len(t) == 1
- This is the second throw. 
- If t[0] == 10 (strike), second throw can be anything 0-10.
- Else second throw <= 10 - t[0].

Case 2: len(t) == 2
- If t[0] == 10 (strike): second throw can be 0-10 (must be <= 10). Actually for a strike, second throw can be 0-10 (doesn't need to be spare). Then we get a third fill ball.
  - Actually if t[0]==10, second throw t[1] can be 0-10. Then need third ball.
- If t[0] + t[1] == 10 (spare): third fill ball, 0-10.
- If t[0] + t[1] < 10: open frame, game over, no more rolls.

Case 3: len(t) == 3
- Validate that the rolls are valid.
- If t[0] == 10 (strike):
  - t[1] can be 0-10.
  - If t[1] == 10: t[2] can be 0-10.
  - Else (t[1] < 10): t[1] + t[2] must == 10 (spare).
- If t[0] < 10:
  - t[0] + t[1] must == 10 (spare).
  - t[2] can be 0-10.

Let me write these validations.

Actually, let me handle the tenth frame more carefully.

```python
        t = self.rolls[9:]

        if len(t) == 1:
            if t[0] == 10:
                if pins > 10:
                    raise ValueError("invalid tenth frame second throw")
            else:
                if pins > 10 - t[0]:
                    raise ValueError("invalid tenth frame second throw")
            self.rolls.append(pins)
            return

        if len(t) == 2:
            if t[0] == 10:
                # strike, second throw 0-10
                if pins > 10:
                    raise ValueError("invalid tenth frame second throw")
                self.rolls.append(pins)
                return
            else:
                if t[0] + t[1] == 10:
                    # spare, need third fill ball
                    if pins > 10:
                        raise ValueError("invalid tenth frame third throw")
                    self.rolls.append(pins)
                    return
                else:
                    # open frame, no more rolls allowed
                    raise ValueError("game complete, cannot roll more")

        if len(t) == 3:
            # game should be complete; reject extra
            raise ValueError("game complete")
```

Wait, but if len(t) == 3, the game is complete, so any additional roll should be rejected.

Now the scoring.

```python
    def score(self):
        if len(self.rolls) < 20:
            raise ValueError("game not complete")

        score = 0
        idx = 0

        for frame in range(10):
            if self.rolls[idx] == 10:
                # strike
                score += 10 + self.rolls[idx + 1] + self.rolls[idx + 2]
                idx += 1
            elif self.rolls[idx] + self.rolls[idx + 1] == 10:
                # spare
                score += 10 + self.rolls[idx + 2]
                idx += 2
            else:
                # open
                score += self.rolls[idx] + self.rolls[idx + 1]
                idx += 2

        return score
```

Now I need to validate the game is complete before scoring. Let me add a completeness check.

Let me think about how to detect a complete game.

A game is complete if:
- Frames 1-9 are complete (all have either 1 or 2 rolls).
- Frame 10 is complete.

Let me write a helper `is_complete()`.

```python
    def is_complete(self):
        rolls = self.rolls
        if len(rolls) < 10:
            return False

        idx = 0
        for frame in range(9):
            if rolls[idx] == 10:
                idx += 1
            else:
                if rolls[idx] + rolls[idx + 1] != 10:
                    return False
                idx += 2

        # tenth frame
        t = rolls[idx:]
        if len(t) < 2:
            return False

        if t[0] == 10:
            # strike, need two more
            if len(t) < 3:
                return False
            if t[1] == 10:
                # second strike, third any
                if len(t) < 3:
                    return False
                return True
            else:
                # spare
                if t[1] + t[2] != 10:
                    return False
                return True
        else:
            if t[0] + t[1] != 10:
                return False
            # spare, need one more
            if len(t) < 3:
                return False
            return True
```

Hmm, let me consolidate. Let me write the final version.

Actually, let me reconsider the roll validation to be clean and correct.

Let me write it all out.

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
                frame += 1
            else:
                first = self.rolls[idx]
                if n == idx + 1:
                    if pins > 10 - first:
                        raise ValueError("too many pins for second throw")
                self.rolls.append(pins)
                return

        # Tenth frame
        t = self.rolls[9:]
        if len(t) == 1:
            if t[0] == 10:
                if pins > 10:
                    raise ValueError("invalid tenth frame second throw")
            else:
                if pins > 10 - t[0]:
                    raise ValueError("invalid tenth frame second throw")
            self.rolls.append(pins)
            return

        if len(t) == 2:
            if t[0] == 10:
                if pins > 10:
                    raise ValueError("invalid tenth frame second throw")
            elif t[0] + t[1] == 10:
                if pins > 10:
                    raise ValueError("invalid tenth frame third throw")
            else:
                raise ValueError("game complete, cannot roll more")
            self.rolls.append(pins)
            return

        raise ValueError("game complete, cannot roll more")
```

Wait, there's an issue. In the while loop for frames 1-9, when we're on the first throw (n == idx + 1 means we just added... no wait).

Let me re-examine. `n = len(self.rolls)` before appending.

In the loop:
- frame starts at 0, idx at 0.
- For each frame, check rolls[idx].
- If it's a strike (10), advance.
- If not:
  - first = rolls[idx]
  - if n == idx + 1: this means the number of rolls equals idx+1, i.e., rolls[idx] is the last one added, so we're about to add the second throw. Validate pins <= 10 - first.
  - else: rolls[idx] is not the last (there's already a second throw), so we're starting a new frame. Just append.

Wait, but there's a subtle issue. When n == idx + 1, rolls[idx] is the last appended roll (the first throw of current frame). We're adding the second throw.

When n > idx + 1, rolls[idx] is the first throw, rolls[idx+1] is the second throw (already there). We're adding the first throw of the next frame.

This looks correct.

But wait, there's an edge case: what if we're adding the first throw of a new frame but the previous frame's second throw hasn't been validated against remaining? Actually the previous second throw was validated when it was added. Good.

Let me also handle: what if pins exceeds 10 in first throw of a frame where previous pins allow. Actually the check `pins > 10` handles the max. And `pins > 10 - first` for second throw.

Now, one concern: the while loop assumes len(self.rolls) >= idx+1 at each step. Since we only enter the loop when n >= 1, and we advance idx carefully, this should be fine. But let me make sure there's no index out of range.

Actually, there's a potential issue: if n is large enough that we pass all 9 frames and reach the tenth. The loop condition `while frame < 9` ensures we process frames 0-8 (9 frames). Good.

Let me also double check the tenth frame handling with the example.

Example: X 5/ 9 0 ...
Rolls: [10, 5, 5, 9, 0, ...]

Let me trace roll():
- roll(10): n=0, append. rolls=[10]
- roll(5): n=1. Loop: frame=0, idx=0. rolls[0]=10, strike. idx=1, frame=1. frame<9. rolls[1] doesn't exist yet (n=1, idx=1, n==idx+1? 1==2? No). So first=rolls[1]... wait rolls[1] doesn't exist!

Hmm, there's a bug. When n=1 and we advance to idx=1, we then check `if self.rolls[idx] == 10` which would be rolls[1] - index out of range.

I need to guard against that. Let me restructure to avoid accessing rolls[idx] when idx >= n.

Better approach: compute frame and position first, then validate.

```python
    def roll(self, pins):
        if pins < 0:
            raise ValueError("pins cannot be negative")
        if pins > 10:
            raise ValueError("pins cannot exceed 10")

        n = len(self.rolls)
        if n == 0:
            self.rolls.append(pins)
            return

        # Determine current frame and position
        frame = 0
        idx = 0
        while frame < 9:
            if self.rolls[idx] == 10:
                idx += 1
            else:
                first = self.rolls[idx]
                if n == idx + 1:
                    # second throw
                    if pins > 10 - first:
                        raise ValueError(...)
                    self.rolls.append(pins)
                    return
                else:
                    # first throw of next frame
                    self.rolls.append(pins)
                    return
            frame += 1

        # tenth frame
        ...
```

Wait, I moved `frame += 1` to after the strike branch. Let me re-check.

```python
        frame = 0
        idx = 0
        while frame < 9:
            if self.rolls[idx] == 10:
                idx += 1
            else:
                first = self.rolls[idx]
                if n == idx + 1:
                    if pins > 10 - first:
                        raise ValueError("too many pins for second throw")
                    self.rolls.append(pins)
                    return
                else:
                    self.rolls.append(pins)
                    return
            frame += 1
```

Now trace:
- roll(10): n=0, append. rolls=[10]
- roll(5): n=1. Loop: frame=0,idx=0. rolls[0]=10 strike. idx=1. frame=1. frame<9. rolls[1]? n=1, idx=1. rolls[1] - index error again!

The problem is the loop continues to check rolls[idx] even when idx >= n. I need to break out of the loop when idx reaches n (meaning we've consumed all rolls and are at the start of a new frame / tenth frame).

Let me add a guard: after advancing idx on a strike, if idx == n, break.

```python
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
                    if pins > 10 - first:
                        raise ValueError("too many pins for second throw")
                    self.rolls.append(pins)
                    return
                else:
                    self.rolls.append(pins)
                    return
            frame += 1
```

Trace roll(5): n=1. Loop: frame=0, idx=0. rolls[0]=10. idx=1. idx==n (1==1), break. frame=0.

Now tenth frame: t = rolls[9:] = rolls[0:] = [10]. len(t)=1. t[0]=10. pins=5 <= 10. append. rolls=[10,5].

- roll(5): n=2. Loop: frame=0, idx=0. rolls[0]=10. idx=1. idx==n? 1==2? No. frame=1. frame<9. rolls[1]=5. Not strike. first=5. n==idx+1? 2==2? Yes. second throw. pins=5 <= 10-5=5. OK. append. rolls=[10,5,5]. frame=1.

- roll(9): n=3. Loop: frame=0,idx=0. rolls[0]=10. idx=1. idx==n? 1==3? No. frame=1. rolls[1]=5. Not strike. first=5. n==idx+1? 3==2? No. First throw of next frame. append. rolls=[10,5,5,9].

- roll(0): n=4. Loop: frame=0,idx=0. rolls[0]=10. idx=1. frame=1. rolls[1]=5. first=5. n==idx+1? 4==2? No. append. rolls=[10,5,5,9,0].

Now scoring. idx=0.
- Frame 0: rolls[0]=10 strike. score += 10 + rolls[1] + rolls[2] = 10+5+5=20. idx=1.
- Frame 1: rolls[1]=5, rolls[2]=5, sum=10 spare. score += 10 + rolls[3]=9 → 19. idx=3.
- Frame 2: rolls[3]=9, rolls[4]=0, sum=9 open. score += 9. idx=5.

Total = 20+19+9 = 48. Correct!

Now let me finalize the tenth frame validation and completeness.

Let me write the complete file.

Actually, let me reconsider the tenth frame roll handling once more with all cases.

Tenth frame: `t = self.rolls[9:]`.

len(t) == 1 (only first throw of tenth):
- t[0] == 10: second throw can be 0-10.
- t[0] < 10: second throw <= 10 - t[0].

len(t) == 2:
- t[0] == 10 (strike): second throw t[1] (0-10), then need third fill ball.
  - Actually I need to validate the second throw here too.
- t[0] < 10:
  - if t[0] + t[1] == 10 (spare): third fill ball 0-10.
  - else (open): game complete, reject.

len(t) == 3:
- game complete, reject.

Let me write:

```python
        t = self.rolls[9:]

        if len(t) == 1:
            if t[0] == 10:
                if pins > 10:
                    raise ValueError("invalid second throw in tenth frame")
            else:
                if pins > 10 - t[0]:
                    raise ValueError("invalid second throw in tenth frame")
            self.rolls.append(pins)
            return

        if len(t) == 2:
            if t[0] == 10:
                # strike: second throw 0-10
                if pins > 10:
                    raise ValueError("invalid second throw in tenth frame")
            elif t[0] + t[1] == 10:
                # spare: third fill ball 0-10
                if pins > 10:
                    raise ValueError("invalid third throw in tenth frame")
            else:
                raise ValueError("game is complete")
            self.rolls.append(pins)
            return

        raise ValueError("game is complete")
```

Now completeness check for score().

```python
    def score(self):
        if not self.is_complete():
            raise ValueError("score not available until the game is complete")

        score = 0
        idx = 0
        for _ in range(10):
            if self.rolls[idx] == 10:
                score += 10 + self.rolls[idx + 1] + self.rolls[idx + 2]
                idx += 1
            elif self.rolls[idx] + self.rolls[idx + 1] == 10:
                score += 10 + self.rolls[idx + 2]
                idx += 2
            else:
                score += self.rolls[idx] + self.rolls[idx + 1]
                idx += 2
        return score
```

Completeness:

```python
    def is_complete(self):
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
                # second strike: third any
                return True
            else:
                # spare: t[1]+t[2]==10
                return t[1] + t[2] == 10
        else:
            if t[0] + t[1] != 10:
                return False
            # spare: need one fill ball
            return len(t) == 3
```

Let me verify completeness for the example rolls [10,5,5,9,0]:
- Frames 1-9:
  - frame 0: r[0]=10 strike. idx=1.
  - frame 1: r[1]=5, r[2]=5, sum=10 spare. idx=3.
  - frame 2: r[3]=9, r[4]=0, sum=9 != 10. Return False.

Good, not complete.

For a complete game with ten frames and proper tenth frame.

Let me test a perfect game: 12 strikes.
rolls = [10]*12.

is_complete:
- frames 1-9: each r[idx]=10 strike. idx increments by 1 each: idx goes 0→1→2→...→9.
- t = r[9:] = [10,10,10]. len=3.
- t[0]=10. len>=3. t[1]=10. return True. 

score:
- frame 0: 10 + 10 + 10 = 30. idx=1.
- frame 1: 10 + 10 + 10 = 30. idx=2.
- ... each frame 30. Total = 300. Correct.

Spare example tenth frame X1/ : rolls = [10,10,10,10,10,10,10,10,10,10,1,2]? Wait, X1/ means strike then spare in tenth: first throw X (10), second throw 1, third throw / (9). So rolls[9]=10, rolls[10]=1, rolls[11]=9.

Let me just trust the logic.

Actually let me double-check the tenth frame scoring for X1/:
Suppose frames 1-9 all open with some values, then tenth = [10,1,2].
tenth frame score: rolls[9]=10, rolls[10]=1, rolls[11]=2.
- frame 9 (index 9): rolls[9]=10 strike. score += 10 + rolls[10] + rolls[11] = 10+1+2 = 13.

For X1/ the tenth frame total should be 10+1+9 = 20. Let me verify: rolls[9]=10, rolls[10]=1, rolls[11]=9.
- strike: 10 + 1 + 9 = 20. Correct!

For XXX: rolls[9]=10, rolls[10]=10, rolls[11]=10.
- strike: 10 + 10 + 10 = 30. Correct!

Great.

Now let me also make sure error messages are meaningful.

Let me also consider: what if someone rolls a third ball in a frame that's already open (frames 1-9)? The while loop would have advanced past that frame, and it would be treated as a new frame's first throw. But the previous frame was open (sum < 10), and we're adding a "first throw" of the next frame. This would incorrectly allow extra balls!

Hmm, this is a problem. I need to detect when a frame is already complete (open) and reject further rolls.

Let me think. In the while loop, after processing a non-strike frame's two throws, I advance idx by 2 and frame by 1. But I don't check if that frame was open. If it's open and there are more rolls to come, that's an error.

Actually, the issue is: when I'm about to add a throw, I determine the current frame. If the current frame is already complete (both throws done and it's open), I should reject.

Let me restructure. The key insight: I'm about to add roll number n (0-indexed, so it's the (n+1)th roll). I determine which frame and position.

Approach: iterate through frames, tracking idx. For each frame:
- If rolls[idx] == 10: strike, this frame uses 1 roll, advance.
- Else: 
  - if idx+1 == n (just the first throw exists): this is the second throw. Validate.
  - if idx+1 < n (both throws exist): check if frame is complete. If open (sum < 10), reject. If spare (sum == 10), advance to next frame.
  - if idx+1 > n... impossible since we add one at a time.

Wait, the condition "idx+1 < n" means there are already 2 rolls for this frame. Let me handle:

```python
        frame = 0
        idx = 0
        while frame < 9:
            if self.rolls[idx] == 10:
                idx += 1
            else:
                first = self.rolls[idx]
                if n == idx + 1:
                    # second throw
                    if pins > 10 - first:
                        raise ValueError("too many pins for second throw")
                    self.rolls.append(pins)
                    return
                elif n > idx + 1:
                    # frame already has two throws
                    if first + self.rolls[idx + 1] < 10:
                        raise ValueError("cannot roll after frame is complete")
                    # spare, advance
                    idx += 2
            frame += 1
```

Wait, but if n > idx + 1 and it's a spare, advance idx by 2 and continue loop. If open, raise.

Let me trace the problematic case: rolls=[10,5,5,9,0], then roll(3) (invalid, frame 2 is open).
n=5. Loop:
- frame=0, idx=0. rolls[0]=10. idx=1. frame=1.
- frame=1, idx=1. rolls[1]=5. first=5. n==idx+1? 5==2? No. n>idx+1? 5>2? Yes. first+rolls[2]=5+5=10, not <10. idx=3. frame=2.
- frame=2, idx=3. rolls[3]=9. first=9. n==idx+1? 5==4? No. n>idx+1? 5>4? Yes. first+rolls[4]=9+0=9 <10. Raise "cannot roll after frame is complete". 

Now let me finalize everything.

Actually, let me reconsider whether the `n > idx + 1` case can happen for a strike frame too. If rolls[idx]==10, we always advance by 1 regardless of n. But what if a strike frame is followed by extra rolls? E.g., rolls=[10, ...]. After a strike, idx advances by 1. The next frame is processed. If extra rolls come, they'd be validated as subsequent frames. But if a later frame is open, we catch it. So the strike case doesn't need the extra check because the loop naturally advances and checks each frame.

But wait, there's still the issue: after the while loop completes all 9 frames (frame reaches 9), we go to tenth frame logic. But what if the game is already complete (all 10 frames done) and someone tries to roll? The while loop would process frames 0-8, advancing idx to 9. Then tenth frame logic with len(t) == 3 raises "game complete". Good.

But what if the tenth frame is complete and we call roll? t = rolls[9:], len 3. The `raise ValueError("game is complete")` at the end handles it. Good.

Let me also handle the case where the while loop might run off the end. After processing 9 frames, idx should be 9 (for a complete game reaching tenth). Let me make sure the loop terminates properly.

Actually, I realize there might be an issue when the game reaches the tenth frame but the tenth frame isn't complete and we're adding rolls. The while loop processes frames 0-8 and breaks when idx==n (all rolls consumed by frames 1-9). Then tenth logic handles it.

Let me write the final complete file.

Let me also double check: the `is_complete` for a game where tenth frame is a spare with one fill ball.

Example: frames 1-9, then tenth = [5, 5, 3].
r = [..., 5, 5, 3].
Frames 1-9 processed. t = [5,5,3].
- t[0]=5, not strike. t[0]+t[1]=10. len==3. Return True.

But wait, is this game actually complete? Fifth frame (tenth) is a spare [5,5] with fill ball [3]. Yes, complete. Score:
- tenth frame: rolls[9]=5, rolls[10]=5, rolls[11]=3.
- Not strike. 5+5=10 spare. score += 10 + rolls[11] = 10+3 = 13.

Correct.

Now let me also verify the tenth frame roll validation for a spare completion.
rolls = [..., 5, 5] (tenth frame first two throws, spare). Now roll(3).
t = [5,5]. len=2. t[0]=5, not strike. t[0]+t[1]=10. spare. pins=3 <= 10. append. rolls = [...,5,5,3]. Good.

Now for a strike completion with second strike then third:
rolls = [..., 10, 10]. tenth = [10,10]. roll(7).
t=[10,10]. len=2. t[0]=10. strike. pins=7 <= 10. append. rolls=[...,10,10,7]. Good.

And the validation for the second throw of a strike tenth frame (t=[10]):
roll(7): t=[10]. len=1. t[0]=10. pins=7<=10. append. rolls=[...,10,7]. Then roll(10): t=[10,7]. len=2. t[0]=10. strike. pins=10<=10. append. rolls=[...,10,7,10]. Then roll(5): t=[10,7,10]. len=3. raise game complete.

Wait, but I need to validate the second throw of a strike tenth frame properly. In len(t)==2 with t[0]==10, I check pins <= 10. But I should also make sure it's a valid state. Actually for a strike tenth frame, second throw can be 0-10 (any), and then a third fill ball. So pins <= 10 is correct.

Hmm wait, but there's a subtle issue. When t[0]==10 and we're adding the second throw, we allow 0-10. But then we need a third ball. When we add the third ball, t=[10, X, ...]. If X==10, third is 0-10. If X<10, third must make a spare (X + third == 10). This is in len(t)==3... but wait, len(t)==3 means game is complete and we reject. That's wrong! The third ball should be allowed.

Let me fix. The third ball addition happens when len(t)==2 and t[0]==10 (adding second throw → creates len 3) OR len(t)==2 and t[0]<10 and spare (adding third → creates len 3).

Wait, I need to re-examine. When we're about to add a roll:
- If current tenth frame has 1 roll (len(t)==1): adding second roll.
- If current tenth frame has 2 rolls (len(t)==2): adding third roll (if valid).
- If current tenth frame has 3 rolls (len(t)==3): game complete, reject.

So the third ball is added when len(t)==2. Let me re-examine my len(t)==2 block:

```python
        if len(t) == 2:
            if t[0] == 10:
                # strike: second throw 0-10
                if pins > 10:
                    raise ValueError("invalid second throw in tenth frame")
            elif t[0] + t[1] == 10:
                # spare: third fill ball 0-10
                if pins > 10:
                    raise ValueError("invalid third throw in tenth frame")
            else:
                raise ValueError("game is complete")
            self.rolls.append(pins)
            return
```

Yes! This handles adding the third ball when len(t)==2. And len(t)==3 rejects. 

Let me re-verify the strike completion:
- roll X (10): t=[10], len=1, append. rolls=[...,10].
- roll X (10): t=[10,10], len=2, t[0]=10, pins=10<=10, append. rolls=[...,10,10].
- roll 7: t=[10,10,7], len=3. raise game complete.

Wait, that's wrong. The third ball (7) should be allowed, but my code rejects it because len(t)==3.

The bug: when I have [10,10] and want to add the third ball, len(t) is 2 (t = rolls[9:] = [10,10]). I add 7 → rolls=[...,10,10,7]. Then when trying to add a fourth (which shouldn't happen), len(t)=3, reject.

So the third ball IS added in the len(t)==2 block. The len(t)==3 block only rejects when someone tries a 4th ball in the tenth frame. Let me re-trace:

- rolls=[...,10] (tenth first throw).
- roll(10): t=rolls[9:]=[10]. len=1. t[0]=10. pins=10<=10. append. rolls=[...,10,10].
- roll(7): t=rolls[9:]=[10,10]. len=2. t[0]=10. pins=7<=10. append. rolls=[...,10,10,7].
- roll(5): t=rolls[9:]=[10,10,7]. len=3. raise game complete.

So the third ball (7) is correctly added. The rejection only happens for a 4th ball. 

Now let me finalize. Let me write the complete file.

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
                    if pins > 10 - first:
                        raise ValueError("too many pins for the second throw of a frame")
                    self.rolls.append(pins)
                    return
                elif n > idx + 1:
                    if first + self.rolls[idx + 1] < 10:
                        raise ValueError("cannot roll after a frame is complete")
                    idx += 2
            frame += 1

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
        for _ in range(10):
            if self.rolls[idx] == 10:
                total += 10 + self.rolls[idx + 1] + self.rolls[idx + 2]
                idx += 1
            elif self.rolls[idx] + self.rolls[idx + 1] == 10:
                total += 10 + self.rolls[idx + 2]
                idx += 2
            else:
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
            if len(t) < 3:
                return False
            if t[1] == 10:
                return True
            return t[1] + t[2] == 10

        if t[0] + t[1] != 10:
            return False
        return len(t) == 3
```

Let me trace through the example once more with the final code to make sure.

rolls: 10, 5, 5, 9, 0.

roll(10): n=0 → append. [10]
roll(5): n=1. Loop: frame=0, idx=0. rolls[0]=10. idx=1. idx==n(1==1) break. t=[10]. len=1. t[0]=10. pins=5<=10. append. [10,5]
roll(5): n=2. Loop: frame=0,idx=0. rolls[0]=10. idx=1. idx==n? 1==2 no. frame=1. rolls[1]=5. first=5. n==idx+1? 2==2 yes. pins=5<=5. append. [10,5,5]
roll(9): n=3. Loop: frame=0,idx=0. rolls[0]=10. idx=1. frame=1. rolls[1]=5. first=5. n==idx+1? 3==2 no. n>idx+1? 3>2 yes. 5+5=10 not<10. idx=3. frame=2. rolls[3]? n=3, idx=3. n==idx+1? 3==4 no. n>idx+1? 3>4 no. So neither branch... 

Bug! When n == idx (not idx+1), neither the `n == idx+1` nor `n > idx+1` branch executes, and we fall through to `frame += 1` and continue. This is wrong.

This happens when we're at the start of a new frame (rolls[idx] is the first throw, and it's the first roll of that frame). In this case, we should just append.

Let me fix the else branch:

```python
            else:
                first = self.rolls[idx]
                if n == idx + 1:
                    if pins > 10 - first:
                        raise ValueError("too many pins for the second throw of a frame")
                    self.rolls.append(pins)
                    return
                elif n == idx:
                    # first throw of a new frame
                    self.rolls.append(pins)
                    return
                else:  # n > idx + 1
                    if first + self.rolls[idx + 1] < 10:
                        raise ValueError("cannot roll after a frame is complete")
                    idx += 2
            frame += 1
```

Trace roll(9): n=3. Loop: frame=0,idx=0. rolls[0]=10. idx=1. frame=1. rolls[1]=5. first=5. n==idx+1? 3==2 no. n==idx? 3==1 no. else: 5+5=10 not<10. idx=3. frame=2. rolls[3]=9. first=9. n==idx+1? 3==4 no. n==idx? 3==3 yes. append. [10,5,5,9].

roll(0): n=4. Loop: frame=0,idx=0. rolls[0]=10. idx=1. frame=1. rolls[1]=5. first=5. n==idx+1? 4==2 no. n==idx? 4==1 no. else: 5+5=10. idx=3. frame=2. rolls[3]=9. first=9. n==idx+1? 4==4 yes. pins=0<=1. append. [10,5,5,9,0].

Score: 48. Correct.

Now let me also verify the "cannot roll after frame complete" for frames 1-9.
rolls=[10,5,5,9,0], roll(3):
n=5. Loop: frame=0,idx=0. rolls[0]=10. idx=1. frame=1. rolls[1]=5. first=5. n==idx+1? 5==2 no. n==idx? 5==1 no. else: 5+5=10 not<10. idx=3. frame=2. rolls[3]=9. first=9. n==idx+1? 5==4 no. n==idx? 5==3 no. else: 9+0=9<10. raise "cannot roll after a frame is complete". Correct.

Now let me verify the tenth frame roll handling once more.

Perfect game (12 strikes):
roll(10) x12.
rolls[0..11] = 10.

Let me check roll 11 (the 11th roll, index 10):
Before: rolls=[10]*10, n=10.
Loop: frame=0,idx=0.
- frame0: rolls[0]=10. idx=1. idx==n? 1==10 no.
- frame1: rolls[1]=10. idx=2. no.
- ... continue until idx=9.
- frame8: rolls[8]=10. idx=9. idx==n? 9==10 no. frame=9. Loop ends (frame not < 9).
t = rolls[9:] = [10]. len=1. t[0]=10. pins=10<=10. append. rolls=[10]*11.

roll 12 (index 11):
Before: rolls=[10]*11, n=11.
Loop: process frames 0-8, idx=9. 
- frame8: rolls[8]=10. idx=9. idx==n? 9==11 no. frame=9. Loop ends.
t = rolls[9:] = [10,10]. len=2. t[0]=10. pins=10<=10. append. rolls=[10]*12.

is_complete: frames 0-8 all strikes, idx=9. t=[10,10,10]. t[0]=10. len>=3. t[1]=10. return True.

score: each frame 30. Total 300. Correct.

Now a spare tenth frame: X (frames 1-9 open), tenth = [5,5,3].
Actually let me use frames 1-9 as simple opens and tenth = [5,5,3].

Let me just trust the logic. I'll write the final file.

One more check: what about the error message for a bonus attempt with open tenth frame. The task mentions:
```python
raise IndexError("cannot throw bonus with an open tenth frame")
```
and
```python
raise ValueError("invalid fill balls")
```

I'll use ValueError with meaningful messages. I think my messages are good.

Let me finalize.

Actually, I want to double-check one edge case: what if the first frame's first throw is more than 10? roll(11): pins>10, raise. Good.

What about negative: roll(-1): raise. Good.

I'm confident. Let me write the final answer.

Let me reconsider the messages to be clear and meaningful.

Final file: