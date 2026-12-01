Let me write a bowling game scorer in Python.

The `BowlingGame` class needs:
- `__init__`: initialize state
- `roll(pins)`: record a roll
- `score()`: compute total score

Let me think about the implementation.

I'll store a list of rolls. Then compute the score by iterating through frames.

Let me think about validation:
- pins must be between 0 and 10
- if pins > remaining pins, raise error
- cannot roll after game is complete
- fill balls rules

Let me write a robust implementation.

```python
class BowlingGame:
    def __init__(self):
        self.rolls = []

    def roll(self, pins):
        if pins < 0 or pins > 10:
            raise ValueError("pins must be between 0 and 10")
        # validate based on game state
        self._validate_roll(pins)
        self.rolls.append(pins)

    def _validate_roll(self, pins):
        # check if game is already complete
        if self._is_game_over():
            raise IndexError("game is already complete")
        # validate pins against remaining pins
        rolls = self.rolls
        frame = 0
        index = 0
        while frame < 9:
            if rolls[index] == 10:  # strike
                # one ball in this frame
                index += 1
            else:
                # two balls
                if rolls[index] is None:
                    return
                remaining = 10 - rolls[index]
                if pins > remaining:
                    raise ValueError("too many pins")
                index += 2
            frame += 1
        # tenth frame
        # handle tenth frame validation
        ...
```

This is getting complex. Let me write a cleaner approach.

Actually, let me think about the standard approach used in the exercism bowling exercise.

Let me handle the tenth frame specially.

Let me write it more carefully.

```python
class BowlingGame:
    def __init__(self):
        self.rolls = []

    def roll(self, pins):
        if pins < 0 or pins > 10:
            raise ValueError("pins must be between 0 and 10")
        if self._is_game_over():
            raise IndexError("cannot roll after game is complete")
        self._check_pins(pins)
        self.rolls.append(pins)

    def _is_game_over(self):
        # simulate to determine if game is complete
        rolls = self.rolls
        if len(rolls) == 0:
            return False
        frame = 0
        index = 0
        while frame < 9:
            if rolls[index] == 10:
                index += 1
            else:
                index += 2
            frame += 1
        # tenth frame
        tenth = rolls[index:]
        if len(tenth) == 0:
            return False
        if tenth[0] == 10:  # strike
            # need two more balls
            return len(tenth) >= 3
        else:
            # spare or open
            return len(tenth) >= 2

    def _check_pins(self, pins):
        rolls = self.rolls
        frame = 0
        index = 0
        while frame < 9:
            if rolls[index] == 10:
                # strike frame, first ball already 10
                if frame == 0:
                    # first ball of game
                    if pins > 10:
                        raise ValueError(...)
                index += 1
            else:
                # second ball
                remaining = 10 - rolls[index]
                if pins > remaining:
                    raise ValueError("too many pins")
                index += 2
            frame += 1
        # tenth frame
        ...
```

Hmm, this is getting complicated because the first ball validation is naturally handled. Let me simplify.

Actually the issue is: for frame 1-9, the first ball can be 0-10. The second ball can be 0 to (10 - first ball). For the tenth frame, it's more complex.

Let me write the validation logic cleanly.

```python
def _check_pins(self, pins):
    rolls = self.rolls
    frame = 0
    index = 0
    # frames 0-8
    while frame < 9:
        first = rolls[index]
        if first == 10:
            # strike, just one ball used, no second ball constraint
            index += 1
        else:
            # second ball in this frame
            if pins > 10 - first:
                raise ValueError("too many pins for this throw")
            index += 1
        frame += 1
    # tenth frame
    # rolls[18:] are tenth frame rolls
    tenth = rolls[18:]
    if len(tenth) == 0:
        # first ball of tenth frame
        return  # pins already checked 0-10
    elif len(tenth) == 1:
        # second ball of tenth frame
        if tenth[0] == 10:
            # first was strike, second ball can be 0-10
            return
        else:
            if pins > 10 - tenth[0]:
                raise ValueError("too many pins for this throw")
            return
    elif len(tenth) == 2:
        # third ball (fill)
        if tenth[0] == 10:
            # strike in first ball
            if tenth[1] == 10:
                # second was also strike, third can be 0-10
                return
            else:
                # spare or open, third ball 0 to (10 - tenth[1])
                if pins > 10 - tenth[1]:
                    raise ValueError("too many pins for this throw")
                return
        else:
            # not a strike first
            if tenth[1] == 10:
                # spare, third ball 0-10
                return
            else:
                # open frame, no third ball allowed
                raise IndexError("cannot throw bonus with an open tenth frame")
```

Wait, but I already check 0-10 at the top of roll(). So the pins > 10 cases are handled. But for fill balls, I need to make sure the frame is valid.

Actually let me reconsider. The check `pins < 0 or pins > 10` handles the basic range. Then `_check_pins` handles the remaining pins logic.

For the open tenth frame with a third ball, we should raise an error. Let me keep that.

Now for `score()`:

```python
def score(self):
    if not self._is_game_over():
        raise IndexError("game is not complete")
    total = 0
    index = 0
    for frame in range(10):
        if index >= len(self.rolls):
            break
        if self.rolls[index] == 10:  # strike
            total += 10 + self.rolls[index+1] + self.rolls[index+2]
            index += 1
        elif self.rolls[index] + self.rolls[index+1] == 10:  # spare
            total += 10 + self.rolls[index+2]
            index += 2
        else:
            total += self.rolls[index] + self.rolls[index+1]
            index += 2
    return total
```

This should work when the game is over. Let me verify with the example.

Example: X 5/ 9 0
rolls = [10, 5, 5, 9, 0]

Frame 0: rolls[0]=10, strike. total += 10 + rolls[1] + rolls[2] = 10 + 5 + 5 = 20. index=1.
Frame 1: rolls[1]=5, rolls[2]=5, sum=10, spare. total += 10 + rolls[3] = 10 + 9 = 19. index=3.
Frame 2: rolls[3]=9, rolls[4]=0, sum=9, open. total += 9. index=5.
Total = 48. Correct!

Let me verify the tenth frame examples.

X1/ : rolls = [10, 1, 9]
Frame 0: rolls[0]=10, strike. total += 10 + rolls[1] + rolls[2] = 10 + 1 + 9 = 20.
Total = 20. Correct!

XXX: rolls = [10, 10, 10]
Frame 0: rolls[0]=10, strike. total += 10 + rolls[1] + rolls[2] = 10 + 10 + 10 = 30.
Total = 30. Correct!

Now let me also think about whether the score should work if game isn't over. The requirement says score() is called only at the very end. But tests might check that raising an error when scoring incomplete game. Let me add that check.

Let me also think about edge cases in validation. What if someone rolls more than needed? E.g., in a frame, first ball 6, second ball 5 (total 11). That should raise. My `_check_pins` handles it.

What about rolling a third ball in a non-tenth frame? E.g., frame 1: 5, 3, then another roll. Let's trace.

After 5, 3: rolls = [5, 3]. `_is_game_over`?
frame 0: rolls[0]=5, not strike, index += 2 = 2. frame=1.
frame 1: rolls[2] doesn't exist... wait, rolls[2] would be index out of range.

Hmm, I need to handle that. Let me fix `_is_game_over` to handle incomplete rolls.

```python
def _is_game_over(self):
    rolls = self.rolls
    frame = 0
    index = 0
    while frame < 9:
        if index >= len(rolls):
            return False
        if rolls[index] == 10:
            index += 1
        else:
            index += 2
        frame += 1
    tenth = rolls[index:]
    if len(tenth) == 0:
        return False
    if tenth[0] == 10:
        return len(tenth) >= 3
    else:
        return len(tenth) >= 2
```

But wait, if someone rolls 5, 3, 2 (a third ball in frame 1), then `_is_game_over`:
frame 0: rolls[0]=5, not strike, index += 2 = 2. frame=1.
frame 1: rolls[2]=2, not strike, index += 2 = 4. frame=2.
... this continues and never returns False properly, but it's moot because `_check_pins` should catch the third ball before it's added.

Actually, the order in roll() is: check `_is_game_over`, then `_check_pins`, then append. So for the third ball (5, 3, 2):
- `_is_game_over` with rolls=[5,3]: frame 0: index=2, frame=1. frame 1: rolls[2] out of range, return False. So game not over, continue.
- `_check_pins(2)`: frame 0: first=rolls[0]=5, not strike, remaining = 10-5=5, pins=2 <= 5, OK. index=1, frame=1. frame 1: first=rolls[1]=3, not strike, remaining=10-3=7, pins=2<=7 OK. index=2, frame=2. frame 2: first=rolls[2]... index out of range!

I need to guard against index out of range in `_check_pins` too. Let me add a check.

Actually, let me restructure `_check_pins` to be robust:

```python
def _check_pins(self, pins):
    rolls = self.rolls
    frame = 0
    index = 0
    while frame < 9:
        if index >= len(rolls):
            return
        first = rolls[index]
        if first == 10:
            index += 1
        else:
            if pins > 10 - first:
                raise ValueError("too many pins for this throw")
            index += 1
        frame += 1
    # tenth frame
    tenth = rolls[18:]
    ...
```

Hmm wait, but if index >= len(rolls) in the while loop, that means we're checking a ball that hasn't been thrown yet. For the third ball case (rolls=[5,3]), after frame 0 (index goes 0->2) and frame 1 (index goes 2->... wait rolls[1]=3, index 1->2). So after frame 1, index=2, frame=2. Then frame 2: index=2 >= len(rolls)=2, return. OK so it returns without raising. That's a bug — the third ball should be rejected!

The issue is that when the game state is invalid (already have 2 balls in a frame but then a third comes), my validation doesn't catch it because the frame counting gets confused.

Let me think differently. The problem is the frame iteration assumes valid state. When there's an extra ball, the iteration goes wrong.

Alternative: I should validate based on position. Let me reconsider.

Actually, a cleaner way: the number of rolls before the tenth frame is always 18 if the game is valid (9 frames × 2 balls max, but strikes reduce it). Let me track differently.

Hmm, let me think about the actual scenario. The third ball in frame 1: rolls = [5, 3], now rolling 2.

The issue: after 2 valid balls in frame 1, we shouldn't allow more balls until frame 2 starts. My frame loop treats rolls[2] as the start of frame 2, which is wrong.

Let me handle this by checking if the current frame is "full" before moving on. Actually, the standard approach: in frames 1-9, if it's not a strike, the frame uses exactly 2 balls. So after 2 balls, the next ball belongs to the next frame.

The problem with [5, 3, 2]: when we process frame 1 with first=rolls[0]=5, we don't use rolls[1]. We use index 0->1. Then frame 2: first=rolls[1]=3... this is treating rolls[1] as the first ball of frame 2, which is wrong.

So the frame loop is fundamentally misaligned when there are extra balls.

Let me think about how to properly detect this. 

Actually, maybe I should just check: when about to add a ball in a non-strike frame, if the frame already has 2 balls, reject.

Let me track the number of balls thrown in the current frame.

Alternative cleaner approach: I'll validate by reconstructing frames and ensuring consistency.

Let me use a different validation strategy. I'll check each new roll against the context of existing rolls.

For a roll at position `i` (0-indexed), I need to know:
- Is it in frames 1-9 or the 10th frame?
- Is it a first or second (or fill) ball?

Let me compute the frame and ball position from the rolls list.

Actually, let me just carefully handle the frame counting. The key insight: in frames 1-9, a strike uses 1 ball, otherwise 2 balls. So I can walk through and figure out where we are.

For validation, when we're about to add roll at index `len(rolls)` (before appending), the frame structure of existing rolls should be consistent.

Let me write `_check_pins` to walk through existing rolls and determine the state:

```python
def _check_pins(self, pins):
    rolls = self.rolls
    index = 0
    for frame in range(9):
        if index >= len(rolls):
            # ball belongs to current frame (frame index), first ball
            # no second ball constraint beyond 10
            return
        if rolls[index] == 10:
            # strike, first ball used, next frame
            index += 1
        else:
            # second ball in this frame
            if pins > 10 - rolls[index]:
                raise ValueError("too many pins for this throw")
            index += 1
    # Now at tenth frame
    # index should be 18 for a valid game
    tenth = rolls[18:]
    ...
```

Wait, but this still has the problem. Let me trace [5, 3, 2] (about to add 2, so rolls=[5,3]):

frame 0: index=0, rolls[0]=5, not strike. Check pins=2 <= 10-5=5. OK. index=1.
frame 1: index=1, rolls[1]=3, not strike. Check pins=2 <= 10-3=7. OK. index=2.
frame 2: index=2, len(rolls)=2, index >= len, return.

So it returns without catching the error. The problem is that after frame 0 uses rolls[0] as first ball and... wait, no. Let me re-trace.

In my loop, for frame 0: rolls[0]=5 is treated as first ball. Since not strike, we check second ball constraint. But we're adding the second ball now (index 2 in the future = rolls[2] which is the "2"). Hmm wait.

Let me re-think. rolls=[5,3] means frame 0 has balls 5 and 3. We're about to add a third ball "2". 

In my loop:
- frame 0: index=0, rolls[0]=5 (first ball of frame 0). Not strike. The new pin count (2) would be... the second ball of frame 0? But frame 0 already has a second ball (3)!

The bug is clear: my loop treats rolls[0]=5 as first ball and then checks the new pins as if it's the second ball, but rolls[1]=3 is already the second ball.

The issue is that the loop advances index incorrectly. For a non-strike frame, both balls are in the rolls already. The new ball is a THIRD ball which shouldn't be allowed.

I think the cleanest fix: when processing a non-strike frame, if the frame already has 2 balls (i.e., we've consumed both), then any additional roll is invalid.

Let me restructure. The real question: given the current rolls, what "slot" is the next ball filling?

Let me compute the frame boundaries properly. I'll walk through frames and count balls:

```python
def _frame_info(self):
    # returns (frame_number, ball_in_frame, is_tenth)
    rolls = self.rolls
    index = 0
    for frame in range(9):
        if rolls[index] == 10:
            # strike: 1 ball
            if ball == 0:  # this is first ball
                ...
        ...
```

This is getting complicated. Let me take yet another approach.

I'll track the state more explicitly. Let me think about what determines validity of a new roll:

The rolls list represents a sequence. I'll validate the new roll by simulating the game up to that point.

Actually, you know what, let me just use the well-known approach from the exercism Python bowling solution. Let me recall it.

The common approach stores rolls and computes frames. Let me write validation carefully.

Let me define a helper that, given the rolls so far, tells me the "current frame" and position within it, and validates the new roll.

```python
class BowlingGame:
    def __init__(self):
        self.rolls = []

    def roll(self, pins):
        if not (0 <= pins <= 10):
            raise ValueError("pins must be between 0 and 10")
        self._validate(pins)
        self.rolls.append(pins)

    def _validate(self, pins):
        rolls = self.rolls
        # Determine frame and position
        frame = 0
        idx = 0
        while frame < 9:
            if idx >= len(rolls):
                # First ball of current frame
                return  # already validated 0-10
            if rolls[idx] == 10:
                # Previous ball was a strike in this frame (first ball),
                # so this is the first ball of next frame
                frame += 1
                idx += 1
            else:
                # This is the second ball of current frame
                if pins > 10 - rolls[idx]:
                    raise ValueError("too many pins")
                frame += 1
                idx += 1
        # Ten frame
        # rolls[18:] is the tenth frame
        tenth = rolls[18:]
        if len(tenth) == 0:
            return
        if tenth[0] == 10:
            # strike first
            if len(tenth) == 1:
                # second ball, can be 0-10
                return
            # len(tenth) == 2
            if tenth[1] == 10:
                # second strike, third ball 0-10
                return
            else:
                # spare or open, third ball up to 10 - tenth[1]
                if pins > 10 - tenth[1]:
                    raise ValueError("too many pins")
                return
        else:
            # not strike first
            if len(tenth) == 1:
                # second ball, up to 10 - tenth[0]
                if pins > 10 - tenth[0]:
                    raise ValueError("too many pins")
                return
            # len(tenth) == 2
            if tenth[1] == 10:
                # spare, third ball 0-10
                return
            else:
                # open frame, no third ball
                raise IndexError("cannot throw bonus with an open tenth frame")
```

Wait, I have a bug in the while loop. Let me re-trace.

The while loop: for frames 0-8, I walk through. For each frame, if the first ball is a strike (rolls[idx]==10), then this frame uses 1 ball, move to next frame. Otherwise, this is the second ball, validate it, move to next frame.

Let me trace [5, 3] then rolling 2:
- frame 0, idx=0: rolls[0]=5, not strike. So this is the second ball of frame 0. Check pins=2 <= 10-5=5. OK. frame=1, idx=1.
- frame 1, idx=1: rolls[1]=3, not strike. So this is the second ball of frame 1. Check pins=2 <= 10-3=7. OK. frame=2, idx=2.
- frame 2, idx=2: idx >= len(rolls)=2. Return.

Still returns without error! The problem persists.

The fundamental issue: when rolls=[5,3], the loop processes rolls[0]=5 as "second ball of frame 0" — but rolls[0] is actually the FIRST ball of frame 0! The loop logic is inverted.

Let me reconsider. The loop should process the FIRST ball of each frame first, then the SECOND ball.

Let me restructure:

```python
def _validate(self, pins):
    rolls = self.rolls
    frame = 0
    idx = 0
    while frame < 9:
        # First ball of this frame
        if idx >= len(rolls):
            return  # first ball not yet thrown; new roll is first ball, already checked 0-10
        if rolls[idx] == 10:
            # strike, first ball done, move to next frame
            frame += 1
            idx += 1
            continue
        # Second ball of this frame
        if idx + 1 >= len(rolls):
            return  # second ball not yet thrown; new roll is second ball
        # rolls[idx+1] is the second ball being added
        if pins > 10 - rolls[idx]:
            raise ValueError("too many pins")
        frame += 1
        idx += 2
    # Ten frame handling
    ...
```

Let me trace [5, 3] then rolling 2:
- frame 0, idx=0: rolls[0]=5, not strike. idx+1=1 < len(rolls)=2. So rolls[1]=3 is the second ball. Check pins=2 <= 10-5=5. OK. frame=1, idx=2.
- frame 1, idx=2: idx >= len(rolls)=2. Return.

Still returns without error! Argh.

The problem is that when rolls=[5,3] and we add 2, the loop sees rolls[1]=3 as the valid second ball of frame 0, validates the new "2" against it (2 <= 5, OK), then advances to frame 1 where idx=2 >= len, and returns. So it thinks the new ball is the second ball of frame 0. But rolls[1]=3 is already the second ball!

The issue: the loop treats the new ball as the second ball of frame 0, but frame 0 already has its second ball (3).

Hmm. The real problem is that the loop can't distinguish "the new ball is the second ball of frame 0" from "frame 0 is already complete."

Let me think about this more carefully. When rolls=[5,3], frame 0 is COMPLETE (2 balls). The next ball (the "2") would be the first ball of frame 1.

So in the loop, when I reach the point where frame 0's second ball is already present, I should move to frame 1. Then in frame 1, idx would point to... but there's no rolls[2] yet, so idx=2 >= len, return. That means the new ball is treated as the first ball of frame 1, which is valid (0-10).

But that's wrong! The new ball "2" is being added as the third ball of frame 0 (a second throw in a frame that already had 2 throws).

Wait, no. Let me reconsider. rolls=[5,3] means frame 0 = {5, 3}. That's a complete frame. The next ball is the first ball of frame 1. If someone throws "2" now, it's the first ball of frame 1, which is VALID. So actually... throwing 2 after [5,3] should be VALID!

Oh! I was wrong. [5, 3] is a complete open frame 0. Adding a "2" starts frame 1. That's perfectly valid. My earlier assumption that [5,3,2] is invalid was WRONG.

Let me reconsider when a third ball in a non-tenth frame is invalid. It's invalid when the frame is NOT complete. E.g., rolls=[5] (only first ball of frame 0 thrown, got 5), then someone throws 3. That's the second ball of frame 0: 5+3=8, valid. Then someone throws 2 more. Now rolls=[5,3,2]. This third ball should be INVALID because frame 0 is complete.

Let me trace rolls=[5,3] then rolling 2 (the invalid third ball):
- frame 0, idx=0: rolls[0]=5, not strike. idx+1=1 < len(rolls)=2. rolls[1]=3 is second ball. Check new pins=2 <= 10-5=5. OK. frame=1, idx=2.
- frame 1, idx=2: idx >= len(rolls)=2. Return.

So it returns OK. But this is WRONG — the "2" is an invalid third ball!

The bug: the loop treats the new "2" as the second ball of frame 0 (validating against rolls[1]=3). But rolls[1]=3 is already the real second ball. The new ball can't be validated as "the second ball" because there's already a second ball.

The problem is my loop's assumption: when idx+1 < len(rolls), it assumes rolls[idx+1] is the second ball AND the new ball is also the second ball. That's contradictory.

I need to restructure. The new ball is being appended at position len(rolls). So:
- If the current frame (at idx) has only its first ball (rolls[idx] exists, rolls[idx+1] doesn't), then the new ball is the second ball.
- If the current frame has both balls already, move to next frame.

So the check should be: is rolls[idx+1] present?

Let me redo:

```python
def _validate(self, pins):
    rolls = self.rolls
    frame = 0
    idx = 0
    while frame < 9:
        if idx >= len(rolls):
            # first ball of current frame not thrown yet
            return
        if rolls[idx] == 10:
            # strike in this frame, first ball thrown, next frame
            frame += 1
            idx += 1
            continue
        # non-strike frame: rolls[idx] is first ball
        if idx + 1 >= len(rolls):
            # second ball not thrown yet, new ball is second ball
            if pins > 10 - rolls[idx]:
                raise ValueError("too many pins")
            return
        # second ball already thrown (rolls[idx+1] exists)
        # this frame is complete, move to next frame
        frame += 1
        idx += 2
    # Ten frame
    ...
```

Now trace rolls=[5,3] then rolling 2 (invalid third ball):
- frame 0, idx=0: rolls[0]=5, not strike. idx+1=1 < len(rolls)=2. So second ball (rolls[1]=3) already exists. Frame complete. frame=1, idx=2.
- frame 1, idx=2: idx >= len(rolls)=2. Return.

Still returns OK! Because after frame 0 completes, we move to frame 1 where idx=2 >= len, so we return (treating new ball as first ball of frame 1).

But the new ball is NOT the first ball of frame 1 — it's a third ball of frame 0!

The core issue: after a frame is complete, I move idx forward. But the new ball hasn't been added yet, so idx=len(rolls) means "next ball is first ball of next frame." This logic assumes the game is at a valid state where the next ball legitimately starts a new frame. But here, the frame is complete and the new ball SHOULD start frame 1. So... is [5,3,2] actually valid?

NO. [5,3] completes frame 0. The next ball legitimately starts frame 1. So [5,3,2] means frame 0 = {5,3}, frame 1 first ball = 2. That's VALID!

Wait, I keep going back and forth. Let me very carefully think.

Bowling rules: Each frame (1-9) allows up to 2 throws. A strike (first throw = 10) means only 1 throw for that frame. Otherwise, 2 throws.

So [5, 3]: frame 0 has 2 throws (5 and 3), total 8, open frame. Frame 0 is DONE.

Now, can you throw a third ball? The next throw would be the first throw of frame 1. YES, that's valid.

So [5, 3, 2] is: frame 0 = {5,3}, frame 1 first throw = 2. VALID.

I was WRONG earlier that [5,3,2] is invalid. It's valid!

When IS a third ball in a non-tenth frame invalid? 

Hmm, actually, in frames 1-9, each frame is either 1 throw (strike) or 2 throws. So after frame 0 completes with 2 throws, the next throw starts frame 1. There's never a "third throw" in a normal frame because the frame either ends at 1 (strike) or 2 throws.

The only way to have an invalid extra throw is:
- Throwing a 3rd throw in a frame that only allows 2 (i.e., after 2 non-strike throws, before the frame is "counted"). But since the frame is complete after 2 throws, the 3rd throw just starts the next frame.

Wait, so when is it actually invalid? Let me think about [5, 6, 2] (first throw 5, second throw 6 — that's 11 pins, impossible).

Trace rolls=[5,6] then rolling 2:
- frame 0, idx=0: rolls[0]=5, not strike. idx+1=1 < len(rolls)=2. Second ball (rolls[1]=6) exists. Frame complete. frame=1, idx=2.
- frame 1, idx=2: idx >= len(rolls)=2. Return.

So the check for "6 > 10-5=5" should have caught it, but it didn't because rolls[1]=6 already exists and we just checked "frame complete, move on."

So the validation "pins > 10 - rolls[idx]" never triggers when the second ball already exists! That's the bug. The validation of the second ball against the first ball should happen when the second ball is being added, not after.

I see. The validation should catch: when adding the second ball of a frame, it must not exceed (10 - first ball). But my loop structure validates it before adding, using the new `pins`. Let me re-examine.

When rolls=[5] and we're adding the second ball (pins=6):
- frame 0, idx=0: rolls[0]=5, not strike. idx+1=1 >= len(rolls)=1. So second ball not thrown yet. New ball is second ball. Check pins=6 > 10-5=5. RAISE! 

So [5] then 6 correctly raises. Good.

When rolls=[5,6] (second ball already thrown, both exist) and we add a third ball (pins=2):
- frame 0, idx=0: rolls[0]=5, not strike. idx+1=1 < len(rolls)=2. Second ball exists. Frame complete. frame=1, idx=2.
- frame 1, idx=2: idx >= len(rolls)=2. Return.

So the third ball is treated as first ball of frame 1. But wait — is that correct? After frame 0 = {5,6} completes, the next ball IS the first ball of frame 1. So [5,6,2] is valid (frame 0 open with 11... no wait, 5+6=11 is impossible, but the validation of 6 against 5 already happened when 6 was added).

Right, the 6 was validated when it was added (against the 5). So by the time rolls=[5,6], both are valid. Adding a 2 starts frame 1. Valid.

OK so actually my original loop structure might be fine, and my concern about [5,3,2] was based on a wrong premise. Let me reconsider the whole thing.

The key validations:
1. pins must be 0-10. ✓ (checked in roll())
2. Second ball of a frame must not exceed (10 - first ball). This is checked when the second ball is added.
3. Tenth frame fill ball rules.

For validation #2, I need to check it at the moment the second ball is added. In my loop, that's the case where "idx+1 >= len(rolls)" (second ball not yet thrown). At that point, the new ball is the second ball, and I check pins <= 10 - rolls[idx]. 

Let me re-examine: when rolls=[5] and adding second ball:
- frame 0, idx=0: rolls[0]=5. idx+1=1 >= len(rolls)=1. Second ball not thrown. Check pins <= 10-5. ✓

When rolls=[10] (strike) and adding second ball (which is first ball of frame 1):
- frame 0, idx=0: rolls[0]=10, strike. frame=1, idx=1.
- frame 1, idx=1: idx >= len(rolls)=1. Return (new ball is first ball of frame 1). ✓

Good.

Now, the tricky part: what if someone throws an extra ball in a frame where the first ball is NOT a strike but the second ball slot is somehow skipped? That can't happen because we add sequentially.

Actually, I realize the loop handles it correctly. Let me also double check: what if the first ball is 10 (strike) and then someone throws a second ball in that same frame (invalid, since strike frames only have 1 ball in frames 1-9)?

Trace rolls=[10] then adding a second ball (pins=5):
- frame 0, idx=0: rolls[0]=10, strike. frame=1, idx=1.
- frame 1, idx=1: idx >= len(rolls)=1. Return (new ball is first ball of frame 1).

So the "5" is treated as the first ball of frame 1. But actually, after a strike in frame 0, the next ball legitimately IS the first ball of frame 1. So [10, 5] is valid (frame 0 strike, frame 1 first ball = 5). Correct!

There's no such thing as a "second ball in a strike frame" for frames 1-9, because the strike frame only has 1 ball and the next ball starts the next frame. So this is all consistent.

Great, so my loop logic is actually correct. Let me re-examine the tenth frame handling.

For the tenth frame, the rules are different because of fill balls.

Tenth frame scenarios:
- Open frame (two throws, sum < 10): no fill balls. Game ends after 2 throws.
- Spare (two throws, sum = 10): 1 fill ball. Game ends after 3 throws.
- Strike (first throw = 10): 2 fill balls. Game ends after 3 throws.

Let me handle the tenth frame in _validate. After the loop (frames 0-8 done), we're in the tenth frame. rolls[18:] gives the tenth frame throws.

```python
    # Ten frame
    tenth = rolls[18:]
    if len(tenth) == 0:
        # first ball of tenth frame, already checked 0-10
        return
    if len(tenth) == 1:
        if tenth[0] == 10:
            # strike first, second ball can be 0-10
            return
        else:
            # second ball, up to 10 - tenth[0]
            if pins > 10 - tenth[0]:
                raise ValueError("too many pins")
            return
    if len(tenth) == 2:
        if tenth[0] == 10:
            # strike first
            if tenth[1] == 10:
                # second strike, third ball 0-10
                return
            else:
                # spare, third ball up to 10 - tenth[1]
                if pins > 10 - tenth[1]:
                    raise ValueError("too many pins")
                return
        else:
            # not strike first
            if tenth[1] == 10:
                # spare, third ball 0-10
                return
            else:
                # open frame, no third ball allowed
                raise IndexError("cannot throw bonus with an open tenth frame")
```

Let me verify the tenth frame cases:

Case: X1/ (strike, spare) = [10, 1, 9]
- Adding 10: tenth=[], first ball. OK.
- Adding 1: tenth=[10], len 1, tenth[0]=10, second ball 0-10. OK.
- Adding 9: tenth=[10,1], len 2, tenth[0]=10, tenth[1]=1 (not strike), spare case, third ball up to 10-1=9. pins=9 <= 9. OK.
Score: frame 0 (tenth): rolls[0]=10 strike. total += 10 + rolls[1] + rolls[2] = 10+1+9 = 20. ✓

Case: XXX = [10, 10, 10]
- Adding 10: tenth=[]. OK.
- Adding 10: tenth=[10], len 1, strike, OK.
- Adding 10: tenth=[10,10], len 2, tenth[0]=10, tenth[1]=10, second strike, third ball 0-10. OK.
Score: frame 0: rolls[0]=10 strike. total += 10 + rolls[1] + rolls[2] = 30. ✓

Case: open tenth = [5, 4] then adding a third ball (2):
- Adding 5: tenth=[]. OK.
- Adding 4: tenth=[5], len 1, not strike, second ball up to 10-5=5. 4<=5 OK.
- Adding 2: tenth=[5,4], len 2, tenth[0]=5 (not strike), tenth[1]=4 (not strike), open frame. RAISE IndexError. ✓

Now let me make sure the while loop for frames 0-8 correctly transitions to the tenth frame at idx=18.

For a game with 9 complete frames (no strikes/tenth yet), idx would be 18 after the loop. rolls[18:] is the tenth frame. Good.

But wait, what if there are strikes in frames 1-9? Each strike advances idx by 1, each non-strike by 2. So after 9 frames, idx = 18 - (number of strikes in frames 1-9). Hmm, that means rolls[18:] might not be the tenth frame if there were strikes!

Wait no. Let me reconsider. If frame 0 is a strike, idx goes 0->1. If frames 1-8 are non-strikes, idx goes 1 -> 1 + 2*8 = 17. Then frame 9 (tenth)... wait, the loop is `while frame < 9`, so frames 0-8 (that's 9 frames), and the tenth frame is frame 9 which is handled separately.

Let me recount. The loop runs for frame in range(9), i.e., frames 0,1,2,...,8. That's 9 frames (frames 1-9 in bowling terminology, or frames 0-8 in 0-indexed). The tenth frame is the 10th frame (index 9).

If all 9 frames (0-8) are non-strikes: idx advances by 2 each time: 0,2,4,...,18. After frame 8, idx=18. rolls[18:] = tenth frame. ✓

If frame 0 is a strike: idx goes 0->1. Then frames 1-8 non-strike: 1,3,5,...,17. After frame 8, idx=17. rolls[17:] = tenth frame. But I hardcoded rolls[18:]! BUG!

Hmm. So I can't hardcode rolls[18:]. I need to track idx.

Let me fix by using idx at the end of the loop:

```python
    # Ten frame
    tenth = rolls[idx:]
    ...
```

Let me re-verify. After the loop, idx points to the start of the tenth frame. rolls[idx:] is the tenth frame throws.

Let me re-trace the tenth frame logic with idx.

Case: frame 0 strike, then tenth frame. rolls=[10, ...tenth throws...]. After loop, idx=1. rolls[1:] = tenth frame. ✓

OK so I should use `rolls[idx:]` instead of `rolls[18:]`. Let me update.

Actually, let me reconsider the whole structure. Let me track idx through the loop and use it.

Let me also reconsider: in the loop, when I hit the tenth frame handling, idx should be at the start of the tenth frame. Let me make sure the loop exits with idx at the right place.

```python
def _validate(self, pins):
    rolls = self.rolls
    idx = 0
    for frame in range(9):
        if idx >= len(rolls):
            # first ball of current frame not thrown
            return
        if rolls[idx] == 10:
            # strike, next frame
            idx += 1
            continue
        if idx + 1 >= len(rolls):
            # second ball of current frame not thrown
            if pins > 10 - rolls[idx]:
                raise ValueError("too many pins")
            return
        # second ball already present, frame complete
        idx += 2
    # Now idx points to tenth frame
    tenth = rolls[idx:]
    if len(tenth) == 0:
        return
    if len(tenth) == 1:
        if tenth[0] != 10 and pins > 10 - tenth[0]:
            raise ValueError("too many pins")
        return
    if len(tenth) == 2:
        if tenth[0] != 10:
            if tenth[1] != 10 and pins > 10 - tenth[1]:
                raise ValueError("too many pins")
            return
        # tenth[0] == 10 (strike)
        if tenth[1] != 10 and pins > 10 - tenth[1]:
            raise ValueError("too many pins")
        return
    # len(tenth) >= 3
    # third ball already thrown
    if tenth[0] != 10:
        # open or spare first two
        if tenth[1] != 10:
            # open frame, no third ball
            raise IndexError("cannot throw bonus with an open tenth frame")
        # spare, third ball exists, but we're adding a fourth? invalid
        raise ValueError("invalid fill balls")
    # tenth[0] == 10
    if tenth[1] != 10:
        # strike then spare, third ball exists, adding fourth? invalid
        raise ValueError("invalid fill balls")
    # two strikes, third ball exists, adding fourth? invalid
    raise ValueError("invalid fill balls")
```

Hmm, the len(tenth) >= 3 cases: if there are already 3 balls in the tenth frame, adding a fourth is invalid. Let me handle that.

Actually, let me simplify. The tenth frame can have at most 3 balls. If len(tenth) >= 3, the game is over (or should be), and adding more is invalid. But I already check `_is_game_over` before... wait, no, I check `_is_game_over` first in roll(), which would catch an over game. But `_is_game_over` should return True when the tenth frame has 3 valid balls.

Let me make sure `_is_game_over` works. Let me write it using the same idx logic.

```python
def _is_game_over(self):
    rolls = self.rolls
    if not rolls:
        return False
    idx = 0
    for frame in range(9):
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
    if tenth[0] == 10:
        return len(tenth) >= 3
    else:
        return len(tenth) >= 2
```

Now, in roll(), the order is:
1. Check pins 0-10.
2. Check if game over (if over, raise).
3. Validate pins against context.
4. Append.

Wait, but if I check `_is_game_over` first, then for a game not yet over, I validate. Let me make sure the validation and game-over are consistent.

Actually, there might be a subtle issue: `_is_game_over` returns False if the game isn't complete, and then `_validate` checks the specific pin constraints. Let me make sure `_validate` doesn't raise for a valid next roll.

Let me trace a full perfect game: 12 strikes = [10]*12.

roll(10) #1: rolls=[], _is_game_over? rolls non-empty? No, rolls empty, return False. _validate: idx=0, frame 0: idx=0 < 0? No, len(rolls)=0, idx >= len, return (first ball). Append. rolls=[10].
roll(10) #2: _is_game_over? idx=0, frame 0: rolls[0]=10, idx=1. frame 1: idx=1 >= len(rolls)=1, return False. So not over. _validate: idx=0, frame 0: rolls[0]=10 strike, idx=1. frame 1: idx=1 >= len(rolls)=1, return (first ball of frame 1). Append. rolls=[10,10].
...
This continues. Let me jump to the tenth frame.

After 9 strikes (rolls=[10]*9), idx after loop = 9. tenth = rolls[9:] = [10] (only the 10th strike so far). Wait, rolls has 9 elements, all 10s. tenth = rolls[9:] = []. len(tenth)=0, return. So the 10th ball is the first ball of the tenth frame.

roll(10) #10: rolls=[10]*9. _is_game_over: idx=0, frames 0-8 all strikes, idx=9. frame done (loop ends). tenth=rolls[9:]=[]. return False. _validate: idx=0, frames 0-8 strikes, idx=9. tenth=rolls[9:]=[]. len 0, return. Append. rolls=[10]*10.

roll(10) #11: rolls=[10]*10. _is_game_over: idx=0, frames 0-8 strikes, idx=9. tenth=rolls[9:]=[10,10]? No wait, rolls has 10 elements. rolls[9:] = [10]. len(tenth)=1. tenth[0]=10, return len(tenth)>=3? 1>=3 False. So not over. _validate: idx=0, frames 0-8 strikes, idx=9. tenth=rolls[9:]=[10]. len 1. tenth[0]=10, so second ball 0-10. OK. Append. rolls=[10]*11.

roll(10) #12: rolls=[10]*11. _is_game_over: idx=9, tenth=rolls[9:]=[10,10]. len 2. tenth[0]=10, return len>=3? 2>=3 False. Not over. _validate: idx=9, tenth=rolls[9:]=[10,10]. len 2. tenth[0]=10. tenth[1]=10 (strike), so third ball 0-10. OK. Append. rolls=[10]*12.

roll(10) #13: rolls=[10]*12. _is_game_over: idx=9, tenth=rolls[9:]=[10,10,10]. len 3. tenth[0]=10, return len>=3? Yes. Game over! So roll(10) raises. ✓

Score of perfect game: each strike frame i gets 10 + next 2 throws.
Frame 0: 10 + rolls[1] + rolls[2] = 10+10+10=30.
Frame 1: 10 + rolls[2] + rolls[3] = 30.
...
Frame 8: 10 + rolls[9] + rolls[10] = 10+10+10=30.
Frame 9 (tenth): rolls[9]+rolls[10]+rolls[11] = 30.
Total

Time is up. Stop thinking and write the final answer now.