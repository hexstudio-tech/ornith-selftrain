Let me analyze the problem. The tests are failing because of my `_game_over()` method. The issue is that my logic for determining when the game is over is flawed.

Let me think about the issue. The error occurs at line 93 which is `raise ValueError("invalid fill balls")`. This means `_validate_last_roll` is being called when there are already 3 rolls in the tenth frame, which shouldn't happen if `_game_over()` correctly returns True.

Wait, let me re-read. The `_game_over()` check happens first in `roll()`:

```python
def roll(self, pins):
    if pins < 0 or pins > 10:
        raise ValueError("pins must be between 0 and 10")
    if self._game_over():
        raise ValueError("cannot roll after the game is complete")
    self._validate_last_roll(pins)
    self._rolls.append(pins)
```

So if `_game_over()` returns True, we raise "cannot roll after the game is complete". If it returns False, we proceed to `_validate_last_roll`.

The error is "invalid fill balls" which is raised in `_validate_last_roll` when `len(tenth) >= 3` (the else branch). This means `_game_over()` returned False even though there are already 3 rolls in the tenth frame.

Let me trace through `_game_over()`:

```python
def _game_over(self):
    rolls = self._rolls
    frame, start = self._frame_count_and_start()
    if frame < 9:
        return False
    tenth = rolls[start:]
    if len(tenth) < 2:
        return False
    r0, r1 = tenth[0], tenth[1]
    if r0 == 10 or r0 + r1 == 10:
        return len(tenth) >= 3
    return len(tenth) >= 2
```

And `_frame_count_and_start`:

```python
def _frame_count_and_start(self):
    rolls = self._rolls
    frame = 0
    i = 0
    while frame < 9 and i < len(rolls):
        if rolls[i] == 10:
            i += 1
        elif i + 1 < len(rolls):
            i += 2
        else:
            break
        frame += 1
    return frame, i
```

Let me trace through a simple game: all zeros.
rolls = [0, 0, 0, 0, ...]

After 10 frames of 2 rolls each = 20 rolls.

Let me trace when we add the 20th roll (the last one). At that point, rolls has 19 elements.

`_frame_count_and_start`:
- frame=0, i=0: rolls[0]=0, i+1 < 19, i=2, frame=1
- frame=1, i=2: rolls[2]=0, i=4, frame=2
- ...continuing...
- frame=8, i=16: rolls[16]=0, i+1=17 < 19, i=18, frame=9
- Now frame=9, loop condition frame < 9 is False, exit.
- return (9, 18)

`_game_over`:
- frame=9, start=18
- tenth = rolls[18:] = [0, 0] (only 18 and 19 exist, but rolls has 19 elements so index 18 exists, index 19 doesn't)

Wait, rolls has 19 elements (indices 0-18). So rolls[18:] = [0] (just one element).

- len(tenth) = 1 < 2, return False. Good, so we can still roll.

Then `_validate_last_roll(0)`:
- frame=9, start=18
- tenth = rolls[18:] = [0]
- len(tenth) == 1
- tenth[0] + pins = 0 + 0 = 0, not > 10, so no error.
- append 0. Now rolls has 20 elements.

Now add 21st roll attempt. `_game_over()`:
- rolls has 20 elements (indices 0-19).
- `_frame_count_and_start`:
  - frame=0, i=0: ... frame=8, i=16: i=18, frame=9
  - frame=9, exit loop.
  - return (9, 18)
- `_game_over`:
  - frame=9, start=18
  - tenth = rolls[18:] = [0, 0]
  - len(tenth) = 2
  - r0=0, r1=0, r0 != 10, r0+r1 = 0 != 10
  - return len(tenth) >= 2 = True

Good, so game is over. So the 21st roll should be rejected with "cannot roll after the game is complete".

Hmm, so where's the bug? Let me think about a strike game.

All strikes: rolls = [10, 10, 10, ...]

Let me trace when adding the last roll. A perfect game is 12 strikes: 10 frames each with a strike, plus 2 fill balls.

Actually with all strikes, each frame is a single roll of 10. So frames 1-9 use 9 rolls (indices 0-8). Frame 10 uses roll 9 (index 9), plus 2 fill balls (indices 10, 11). Total 12 rolls.

Let me trace adding the 12th roll. Before that, rolls has 11 elements (indices 0-10).

`_frame_count_and_start`:
- frame=0, i=0: rolls[0]=10, i=1, frame=1
- frame=1, i=1: rolls[1]=10, i=2, frame=2
- ...
- frame=8, i=8: rolls[8]=10, i=9, frame=9
- frame=9, exit loop.
- return (9, 9)

`_game_over`:
- frame=9, start=9
- tenth = rolls[9:] = [10, 10] (indices 9, 10)
- len(tenth) = 2
- r0=10 == 10, so return len(tenth) >= 3 = False

Good, so game not over. We can add the 12th roll.

`_validate_last_roll(10)`:
- frame=9, start=9
- tenth = rolls[9:] = [10, 10]
- len(tenth) == 2
- r0=10, r1=10. r0 == 10, so check r1 != 10 (False, r1 == 10), so no error.
- append 10. Now rolls has 12 elements.

Add 13th roll attempt. `_game_over()`:
- rolls has 12 elements.
- `_frame_count_and_start`:
  - frame=0..8: i goes 0->1->...->9, frame=9
  - return (9, 9)
- `_game_over`:
  - frame=9, start=9
  - tenth = rolls[9:] = [10, 10, 10]
  - len(tenth) = 3
  - r0=10 == 10, return len(tenth) >= 3 = True

Good, game over. 13th roll rejected.

Hmm, so my logic seems correct for these cases. Let me think about what's actually failing.

Wait, the error trace shows the failure is at line 93 in `_validate_last_roll`, the `else: raise ValueError("invalid fill balls")`. This means `_game_over()` returned False but there are already 3 rolls in the tenth frame.

Let me think about when the tenth frame has 3 rolls but `_game_over()` returns False.

If tenth has 3 rolls, len(tenth) >= 3. In `_game_over`:
```python
if r0 == 10 or r0 + r1 == 10:
    return len(tenth) >= 3
return len(tenth) >= 2
```
If len(tenth) >= 3, then:
- if r0 == 10 or r0+r1 == 10: return True
- else: return len(tenth) >= 2 = True

So if len(tenth) >= 3, `_game_over()` always returns True. So `_validate_last_roll`'s else branch (len >= 3) should never be reached if `_game_over()` works correctly...

Unless `_frame_count_and_start` returns a `start` that's wrong, causing `tenth` to be computed incorrectly.

Let me reconsider. The issue might be with how `_frame_count_and_start` handles the tenth frame rolls.

Let me trace a spare in the last frame scenario. Actually, let me think about a specific failing test.

Let me look at `test_all_strikes_is_a_perfect_game`. That should be the 12 strikes.

Hmm wait, let me re-trace. Actually maybe the issue is in `_frame_count_and_start` when we're in the middle of the tenth frame.

Let me trace adding the 11th roll (index 10) in the all-strikes game. Before that rolls has 10 elements (indices 0-9).

`_frame_count_and_start`:
- frame=0, i=0: rolls[0]=10, i=1, frame=1
- ...
- frame=8, i=8: rolls[8]=10, i=9, frame=9
- return (9, 9)

`_game_over`:
- frame=9, start=9
- tenth = rolls[9:] = [10] (only index 9)
- len(tenth) = 1 < 2, return False

Good.

`_validate_last_roll(10)`:
- tenth = rolls[9:] = [10]
- len(tenth) == 1
- tenth[0] + pins = 10 + 10 = 20 > 10! 

Uh oh. This raises ValueError "two rolls in a frame cannot sum to more than 10".

Wait, but this is the tenth frame with a strike on the first roll. The second roll can also be a strike. So the check `tenth[0] + pins > 10` is wrong for the tenth frame when the first roll is a strike!

In the tenth frame, after a strike (r0=10), the next roll can be anything 0-10, not constrained by the sum. So my validation is wrong.

Let me reconsider `_validate_last_roll` for the tenth frame when len(tenth) == 1.

```python
if len(tenth) == 1:
    if tenth[0] + pins > 10:
        raise ValueError(...)
```

This is wrong. If tenth[0] == 10 (strike), then the second roll can be 0-10. If tenth[0] != 10, then tenth[0] + pins <= 10.

Actually, the correct check for the second roll in the tenth frame:
- If tenth[0] == 10: pins can be 0-10 (no sum constraint)
- If tenth[0] != 10: tenth[0] + pins <= 10

So:
```python
if len(tenth) == 1:
    if tenth[0] != 10 and tenth[0] + pins > 10:
        raise ValueError(...)
```

Hmm, but the error message in the test trace is "invalid fill balls" not the sum error. Let me reconsider.

Actually wait, the test trace shows the failure at line 93 which is the else branch. But maybe different tests fail at different points. The summary just shows the last exception type and location. Let me focus on the actual logic.

Actually, the problem is my whole approach to validation is convoluted and buggy. Let me rewrite it more cleanly.

Let me reconsider the whole design. I'll keep it simpler.

Let me think about the rules for the tenth frame:
- Normal frames (1-9): two rolls max, unless strike (one roll).
- Tenth frame: 
  - If open (both rolls sum < 10): game ends after 2 rolls.
  - If spare (both rolls sum == 10): one fill ball.
  - If strike (first roll == 10): two fill balls.

Constraints:
- Each roll: 0-10 pins.
- In a normal frame (frames 1-9), the two rolls can't sum to more than 10 (unless first is strike, but then there's no second roll).
- In the tenth frame:
  - After first roll:
    - If first roll == 10: second roll can be 0-10, third roll can be 0-10 (but second and third constrained: if second is strike, third can be 0-10; else second+third <= 10).
    - If first roll != 10: second roll must make sum <= 10.
  - After second roll:
    - If first + second == 10 (spare) or first == 10 (strike): one or two fill balls allowed.
    - Otherwise (open): game over.

Let me rewrite with a cleaner approach. I'll track rolls and validate each roll based on the game state.

Actually, let me simplify by validating based on the rolls array and the frame structure.

Let me write a cleaner validation. For each new roll, I need to determine:
1. What frame am I in?
2. Is this the first or second (or fill) roll of that frame?
3. Are the pins valid?

Let me think of a different approach. I'll compute the frame boundaries dynamically.

Actually, let me reconsider. The cleanest approach might be to determine validity at the time of rolling.

Let me define a helper that, given the current rolls, figures out the current frame number (0-9) and how many rolls are in the current frame.

Hmm, but the tenth frame is special.

Let me use a well-known approach. I'll iterate through rolls to determine frame boundaries.

Actually, let me think about this more carefully and write robust validation.

For each roll, I want to check:
1. pins between 0 and 10.
2. The roll is allowed given the game state.
3. After adding this roll, don't exceed the max rolls.

Let me write a function `_is_valid_roll(pins)` that checks the current roll.

Approach: Determine the current frame and position.

```python
def _current_frame_info(self):
    """Returns (frame_index, rolls_in_current_frame) or None if game is complete."""
    rolls = self._rolls
    frame_index = 0
    i = 0
    while frame_index < 9:
        if i >= len(rolls):
            break
        if rolls[i] == 10:  # strike, single roll
            i += 1
        else:
            if i + 1 >= len(rolls):
                # second roll pending
                break
            i += 2
        frame_index += 1
    else:
        # frame_index reached 9 (loop completed without break)
        # but we need to handle...
        pass
    ...
```

This is getting complicated. Let me think differently.

Let me just track the rolls and validate based on reconstructing frames.

Actually, I think the cleanest is to validate the roll against the rules using the current rolls list. Let me think about what constraints apply.

Let me define the validation function based on the rolls so far (before adding the new one):

```python
def _validate(self, pins):
    rolls = self._rolls
    if len(rolls) < 10:
        # We're in frames 1-9 (index 0-8), or mid-frame
        self._validate_normal_frame(pins)
    else:
        self._validate_tenth_frame(pins)
```

Hmm, but the boundary between frame 9 and frame 10 isn't simply at len 10.

Let me think again. Let me determine the frame boundaries.

Frames 1-9: each is either 1 roll (strike) or 2 rolls. So frames 1-9 use between 9 and 18 rolls.

Let me write a function to get the start index of a given frame (0-indexed frame).

```python
def _frame_start(self, frame):
    """Start index of frame (0-indexed)."""
    rolls = self._rolls
    start = 0
    for f in range(frame):
        if rolls[start] == 10:
            start += 1
        else:
            start += 2
    return start
```

Then for validation, I figure out which frame the new roll belongs to.

Actually, let me take yet another approach that's cleaner. I'll validate the entire game state after each roll by checking invariants. But that's also complex.

Let me go back to basics. I think the cleanest robust solution is:

1. Validate pins range (0-10) always.
2. Determine the current frame and roll position.
3. Apply frame-specific rules.

Let me write it carefully.

```python
class BowlingGame:
    def __init__(self):
        self._rolls = []

    def roll(self, pins):
        self._validate(pins)
        self._rolls.append(pins)

    def score(self):
        if not self._is_complete():
            raise ValueError("Cannot score an incomplete game")
        rolls = self._rolls
        total = 0
        i = 0
        for frame in range(10):
            if rolls[i] == 10:  # strike
                total += 10 + rolls[i+1] + rolls[i+2]
                i += 1
            elif rolls[i] + rolls[i+1] == 10:  # spare
                total += 10 + rolls[i+2]
                i += 2
            else:  # open
                total += rolls[i] + rolls[i+1]
                i += 2
        return total

    def _validate(self, pins):
        if pins < 0 or pins > 10:
            raise ValueError("pins must be between 0 and 10")
        rolls = self._rolls
        # Determine current frame
        frame = 0
        i = 0
        while frame < 9 and i < len(rolls):
            if rolls[i] == 10:
                i += 1
            elif i + 1 < len(rolls):
                i += 2
            else:
                break
            frame += 1
        
        if frame < 9:
            # Normal frame
            if len(rolls) - i == 1:
                # Second roll of normal frame
                if rolls[i] + pins > 10:
                    raise ValueError("Cannot knock down more pins than available")
            # else first roll, always ok (already checked range)
        else:
            # Tenth frame
            self._validate_tenth(pins)

    def _validate_tenth(self, pins):
        rolls = self._rolls
        # Find start of tenth frame
        start = self._frame_start(9)
        tenth = rolls[start:]
        if len(tenth) == 1:
            r0 = tenth[0]
            if r0 != 10 and r0 + pins > 10:
                raise ValueError("Cannot knock down more pins than available")
        elif len(tenth) == 2:
            r0, r1 = tenth[0], tenth[1]
            if r0 == 10:
                # First was strike; second roll 0-10, but if not strike, second+third <= 10
                if r1 != 10 and r1 + pins > 10:
                    raise ValueError("Cannot knock down more pins than available")
            elif r0 + r1 == 10:
                # Spare; fill ball 0-10
                pass  # range already checked
            else:
                raise ValueError("Cannot roll after game is complete")
        else:
            raise ValueError("Cannot roll after game is complete")

    def _frame_start(self, frame):
        rolls = self._rolls
        start = 0
        for f in range(frame):
            if rolls[start] == 10:
                start += 1
            else:
                start += 2
        return start

    def _is_complete(self):
        rolls = self._rolls
        frame = 0
        i = 0
        while frame < 9 and i < len(rolls):
            if rolls[i] == 10:
                i += 1
            elif i + 1 < len(rolls):
                i += 2
            else:
                break
            frame += 1
        if frame < 9:
            return False
        # Tenth frame
        start = self._frame_start(9)
        tenth = rolls[start:]
        if len(tenth) < 2:
            return False
        r0, r1 = tenth[0], tenth[1]
        if r0 == 10 or r0 + r1 == 10:
            return len(tenth) >= 3
        return len(tenth) >= 2
```

Wait, there's still an issue with the tenth frame validation. Let me reconsider.

When we're in the tenth frame and `len(tenth) == 2` with `r0 + r1 == 10` (spare), the fill ball can be 0-10. But wait, can it? Yes, a spare gives one fill ball of 0-10.

But actually, there's a subtle case: what if r0 == 10 (strike) and r1 != 10? Then r1 + pins must be <= 10 for the third roll. And if r1 == 10, third roll can be 0-10. That's what I have.

But wait, there's another subtle issue. In the tenth frame, if r0 != 10 and r0 + r1 < 10 (open frame), then we should NOT allow a third roll. My code raises "Cannot roll after game is complete" in that case. Good.

But hold on — when `len(tenth) == 2` and it's an open frame, `_is_complete()` returns True (len >= 2 and not strike/spare). So we'd never reach `_validate_tenth` with an open tenth frame's third roll because `_is_complete` (via `_validate`'s frame check)... 

Wait, no. Let me re-check. In `_validate`, I compute `frame` by iterating. If we're in the tenth frame (frame == 9), I call `_validate_tenth`. But `_validate_tenth` with len(tenth) == 2 and open frame raises "Cannot roll after game is complete". That's the right message.

But actually, would `_is_complete` already catch this? No, because `_validate` doesn't check `_is_complete`. It directly validates. Hmm, but that's fine as long as the message is right.

Wait, but actually there's a subtlety. When the tenth frame is open (2 rolls, sum < 10), the game is complete. If someone tries to roll a third time, we want to raise an error. My `_validate_tenth` handles this: len(tenth) == 2, r0 + r1 != 10 and r0 != 10, so it goes to else and raises "Cannot roll after game is complete". Good.

But wait, what about the case where the game is complete and someone rolls? Let me make sure the error message matches what tests expect. The task description gives examples:
- `raise IndexError("cannot throw bonus with an open tenth frame")`
- `raise ValueError("invalid fill balls")`

Hmm, these are just examples. Let me think about what the actual tests check. The tests probably just check that an exception is raised (ValueError), not necessarily the exact message. But the instructions say "The tests will only pass if you both raise the exception and include a message with it." So they check that a message is included. Let me make sure I raise ValueError with a message.

Actually, re-reading: "When you do this, you should always include a meaningful error message". And "The tests will only pass if you both raise the exception and include a message with it." 

Hmm, this is ambiguous. It might mean the tests check for a specific exception type and/or message. Let me look at typical bowling test suites (this is the exercism bowling exercise).

In the exercism Python bowling test, the tests typically check `with self.assertRaises(ValueError):` without checking the message. But the instructions here emphasize messages. Let me use ValueError consistently with meaningful messages.

Actually, wait. Let me reconsider. The instructions show `IndexError` in one example and `ValueError` in another. This is confusing. Let me use `ValueError` for all validation errors since that's the most common and the primary example.

Hmm, but actually the first example uses IndexError. Let me re-read:

```python
# example when a bonus is attempted with an open tenth frame
raise IndexError("cannot throw bonus with an open tenth frame")

# example when fill balls are invalid
raise ValueError("invalid fill balls")
```

These are just illustrative examples of how to raise exceptions with messages. They're not prescriptive about which type to use. The exercism tests for bowling typically just check `assertRaises(ValueError)`. Let me use ValueError for everything to be safe, since that's what the original test failures showed (ValueError being raised).

Actually, let me reconsider. The key issue is that the tests are failing because of logic errors, not message issues. Let me focus on fixing the logic and use ValueError throughout with clear messages.

Let me reconsider the whole thing and make it robust. Let me re-examine potential edge cases.

Actually, I realize there might be an issue with how I detect the current frame in `_validate`. Let me re-examine.

In `_validate`:
```python
frame = 0
i = 0
while frame < 9 and i < len(rolls):
    if rolls[i] == 10:
        i += 1
    elif i + 1 < len(rolls):
        i += 2
    else:
        break
    frame += 1
```

This iterates through frames. When it breaks out because we're mid-frame (only first roll of a frame recorded), `frame` is the current frame index and `i` points to the current roll.

Wait, let me trace. Say rolls = [5, 3] (frame 0 has 2 rolls, frame 1 has... wait no).

rolls = [5, 3]: 
- frame=0, i=0: rolls[0]=5 != 10, i+1=1 < 2, so i=2, frame=1
- frame=1, i=2: i < 2 is False (len(rolls)=2), loop condition `i < len(rolls)` is False, exit.
- So frame=1, i=2. This means we've completed frame 0 and are at the start of frame 1 (which has 0 rolls so far).

Now if we add a roll to frame 1: pins. `_validate_tenth`? No, frame=1 < 9, so normal frame. len(rolls) - i = 2 - 2 = 0, so it's the first roll of frame 1. No constraint. Good.

rolls = [5]:
- frame=0, i=0: rolls[0]=5 != 10, i+1=1 < 1? No, i+1=1, len(rolls)=1, so i+1 < len(rolls) is 1 < 1 False. So else: break.
- frame=0, i=0.
Now add second roll. frame=0 < 9, normal frame. len(rolls) - i = 1 - 0 = 1, so second roll. Check rolls[0] + pins = 5 + pins > 10. Good.

OK the frame detection seems right.

Now, the issue in the original code was `_validate_last_roll` and `_game_over`. Let me make sure my new `_validate` and `_is_complete` are correct.

Let me re-examine `_validate_tenth` for the all-strikes case.

All strikes, adding the 3rd roll of the tenth frame (12th overall). Before: rolls has 11 elements (indices 0-10), all 10s.

`_validate`:
- frame detection:
  - frame=0, i=0: rolls[0]=10, i=1, frame=1
  - ... frame=8, i=8: rolls[8]=10, i=9, frame=9
  - frame=9, loop exits (frame < 9 False).
  - frame=9, i=9.
- frame == 9, call `_validate_tenth(10)`.
- `_validate_tenth`:
  - start = _frame_start(9). Let me compute: rolls[0..8] all 10s, so start increments by 1 each time: after 9 iterations, start = 9.
  - tenth = rolls[9:] = [10, 10] (indices 9, 10).
  - len(tenth) == 2.
  - r0=10, r1=10. r0 == 10, so check r1 != 10 (False), no error.
  - OK. Append 10.

Good. Now the 13th roll attempt. rolls has 12 elements.
`_validate`:
- frame detection: frame=9, i=9 (same as before, since all strikes).
- `_validate_tenth(10)`:
  - tenth = rolls[9:] = [10, 10, 10].
  - len(tenth) == 3.
  - else: raise "Cannot roll after game is complete". 

Good.

Now let me check `_is_complete` for all strikes. After 12 rolls:
- frame detection in `_is_complete`: frame=9, i=9.
- frame == 9, not < 9.
- start = 9. tenth = rolls[9:] = [10,10,10]. len >= 2. r0=10 == 10, return len >= 3 = True. 

Score:
- frame 0: rolls[0]=10, strike. total += 10 + rolls[1] + rolls[2] = 10+10+10=30. i=1.
- frame 1: rolls[1]=10, total += 10+rolls[2]+rolls[3]=30. i=2.
- ... frames 0-8: each 30. That's 9*30 = 270. i=9.
- frame 9: rolls[9]=10, strike. total += 10 + rolls[10] + rolls[11] = 10+10+10=30. i=11.
- total = 270 + 30 = 300. Correct!

Now let me check the spare tenth frame. E.g., game ends with a spare in frame 10.

Let me construct: frames 1-9 are all "0 0" (open), frame 10 is "5 / X" — wait, let me think of a concrete test.

Actually let me just check the logic generally.

Tenth frame spare: rolls = [0,0] * 9 + [5, 5, X] where X is 0-10.
So rolls = [0,0,0,0,...(18 zeros)...,5,5,X]. Total 21 rolls.

Adding the 21st roll (X). Before: rolls has 20 elements (18 zeros + 5,5).
`_validate`:
- frame detection:
  - frames 0-8: each [0,0], i increments by 2 each time. After 9 frames, i=18, frame=9.
  - Wait let me trace: frame=0,i=0: rolls[0]=0, i+1=1 < 20, i=2, frame=1. ... frame=8, i=16: rolls[16]=0, i=18, frame=9. Loop exits.
  - frame=9, i=18.
- `_validate_tenth`:
  - start = _frame_start(9). Frames 0-8 all have rolls[start]=0 (not 10), so start += 2 each: after 9 iterations start = 18.
  - tenth = rolls[18:] = [5, 5] (indices 18, 19).
  - len(tenth) == 2.
  - r0=5, r1=5. r0 != 10. r0 + r1 = 10 == 10 (spare). So the elif branch: range already checked, no error.
  - OK. Append X.

Now `_is_complete`:
- frame=9, i=18.
- start=18. tenth = [5,5,X]. len >= 2. r0=5, r0 != 10, r0+r1=10 == 10 (spare). return len >= 3 = True (len is 3). 

Score:
- frames 0-8: all open [0,0], total += 0. i goes 0->18. total=0.
- frame 9: rolls[18]=5, rolls[19]=5, sum=10, spare. total += 10 + rolls[20] = 10 + X. i=20.
- total = 10 + X. For X=5 (spare then 5): 15. Correct.



Now let me check the tricky case: "test_points_scored_in_the_roll_after_a_sare" type. Let me check a strike followed by spare-like in tenth.

Actually, let me check "test_a_strike_with_the_one_roll_bonus_after_a_spare_in_the_last_frame_does_not_get_a_bonus". This is the case where the tenth frame is like: first roll strike? No wait.

Hmm, "a strike with the one roll bonus after a spare in the last frame does not get a bonus". Let me think. This is the tenth frame: X (strike) then 9 then... no.

Actually this refers to: tenth frame first two rolls are a strike (10) and then a non-strike. Wait no.

Let me think about the scenario: In the tenth frame, if the first roll is a strike (10), you get two fill balls. If first roll is not a strike but first+second = 10 (spare), you get one fill ball.

The tricky case: tenth frame rolls are [10, 5, ...]. First is strike, second is 5. Since first is strike, we need two fill balls: the second roll (5) and a third roll. But wait, if first is strike (10) and second is 5, that's not a spare (10+5=15 != 10). Hmm.

Actually the case is: tenth frame [10, X, Y] where first is strike. We need Y (third roll). If X != 10, then X + Y <= 10.

But there's a specific test: "test_a_strike_with_the_one_roll_bonus_after_a_spare_in_the_last_frame_does_not_get_a_bonus". I think this is: tenth frame where first roll is 5, second is 5 (spare), third roll is 10 (strike). The third roll is a strike but it doesn't get a bonus (since it's a fill ball). So the tenth frame total is 5+5+10 = 20.

Let me verify my `_validate_tenth` handles this. rolls = [..., 5, 5, 10] (tenth frame).

Adding the 10 (third roll). Before: rolls has ..., 5, 5 (tenth frame has 2 rolls).
`_validate_tenth`:
- tenth = [5, 5]. len == 2. r0=5, r1=5. r0 != 10, r0+r1=10 (spare). elif branch: no error. Append 10. Good.

Score: frame 9: rolls[18]=5, rolls[19]=5, spare. total += 10 + rolls[20] = 10 + 10 = 20. Correct.

Now "test_bonus_rolls_for_a_strike_in_the_last_frame_must_be_rolled_before_score_can_be_calculated" — this tests that you can't score before all fill balls are rolled. My `_is_complete` handles this.

Let me check: tenth frame [10, 5] (strike then 5, only 2 rolls). `_is_complete`:
- tenth = [10, 5]. len >= 2. r0=10 == 10, return len >= 3 = False (len is 2). So not complete. Good, can't score yet.

Now let me check "test_second_bonus_roll_after_a_strike_in_the_last_frame_cannot_score_more_than_10_points". Tenth frame [10, 5, 6]. Adding the 6 (third roll).
`_validate_tenth`:
- tenth = [10, 5]. len == 2. r0=10, r1=5. r0 == 10. r1 != 10 (5 != 10). r1 + pins = 5 + 6 = 11 > 10. Raise error. 

Now "test_two_bonus_rolls_after_a_strike_in_the_last_frame_can_score_more_than_10_points_if_one_is_a_strike". Tenth frame [10, 10, 5] or [10, 5, 10]? Let me think. If [10, 10, X]: first strike, second strike, then third can be 0-10. Adding third roll X (say 5).
`_validate_tenth`:
- tenth = [10, 10]. len == 2. r0=10, r1=10. r0 == 10. r1 != 10? No, r1 == 10. So no error. Append 5. Good.

If [10, 5, 10]: first strike, second 5, third strike (10). But wait, if second is 5 (not strike), then third must be <= 5 (5 + 10 = 15 > 10). So [10, 5, 10] should be invalid! Let me check.
`_validate_tenth`:
- tenth = [10, 5]. len == 2. r0=10, r1=5. r0 == 10. r1 != 10 (True). r1 + pins = 5 + 10 = 15 > 10. Raise error. Correct, this is invalid.

Now the valid case for "can score more than 10": [10, 10, 10] (three strikes) or [10, 10, X]. E.g., [10, 10, 5]: total = 10 + (10+5) ... wait the tenth frame total is just pins knocked = 10+10+5 = 25 > 20. That's the "can score more than 10" case. Good.

Now let me check the normal frame constraint more carefully. "test_bonus_roll_after_a_strike_in_the_last_frame_cannot_score_more_than_10_points" — covered.

Let me check "test_two_bonus_rolls_after_a_strike_in_the_last_frame_cannot_score_more_than_10_points". Tenth frame [10, 5, 5]. Adding third roll 5. tenth=[10,5]. r0=10, r1=5. r1 != 10. r1 + pins = 5+5=10, not > 10. OK, allowed. Score: 10+5+5 = 20. Good.

Now let me check normal frames. "test_points_scored_in_the_two_rolls_after_a_strike_are_counted_twice_as_a_bonus". This is about scoring, which my score() handles.

Let me check the constraint that in a normal frame, second roll can't exceed remaining pins. "test_two_rolls_in_a_frame_cannot_score_more_than_10_points" or similar. My `_validate` handles: len(rolls) - i == 1, check rolls[i] + pins > 10.

Wait, but there's an edge case: what if the first roll of a normal frame is a strike? Then there's no second roll. But my frame detection handles that: if rolls[i] == 10, i += 1 (single roll). So the next roll starts a new frame. Good.

But what about the constraint that a strike in frame 1-9 must actually be 10 pins? That's covered by the range check (pins <= 10). And if someone rolls 10 in a frame, it's treated as a strike. Good.

Hmm wait, but there's a subtle issue. What if in a normal frame, the first roll is 10 (strike) — then it's a single roll. But what if someone rolls 10 as the SECOND roll of a normal frame? That would be invalid because the first roll would have to be 0 for the sum to be 10. Let me check.

rolls = [0, 10] in a normal frame. Adding the 10 (second roll). frame detection:
- frame=0, i=0: rolls[0]=0 != 10, i+1=1 < 2, i=2, frame=1.
- frame=1, i=2. Loop exits (frame < 9 but we already... wait).

Hmm wait, let me re-trace. rolls = [0, 10] (2 rolls in frame 0).
- frame=0, i=0: rolls[0]=0 != 10. i+1=1 < 2 (len=2). So i=2, frame=1.
- Now frame=1, i=2. Loop: frame < 9 True, i < len(rolls)? 2 < 2 False. Exit.
- frame=1, i=2.

Now adding a third roll (to frame 1). `_validate`:
- frame=1 < 9, normal frame. len(rolls) - i = 2 - 2 = 0. First roll of frame 1. No constraint.

But wait, that's wrong! rolls = [0, 10] means frame 0 has rolls 0 and 10. But 0 + 10 = 10, which would be a spare! Actually 0 + 10 = 10 is a valid spare. So frame 0 = spare. Then the third roll is the fill ball for the spare, but this is frame 0 (not the tenth frame), so it shouldn't be a fill ball.

Hmm, actually 0 followed by 10 is a spare (all 10 pins down across two rolls). This is valid. So the third roll would be... in frame 1, first roll. But that's treating it as a normal frame continuation, which is wrong because a spare in frame 0 should get a bonus from frame 1's first roll.

Wait, no. Let me reconsider. In bowling, if frame 0 is a spare (0 then 10), then frame 0's score is 10 + (first roll of frame 1). So the "fill ball" concept only applies to the tenth frame. For normal frames, the bonus is just the next roll, which naturally happens as part of the next frame.

So rolls = [0, 10, 5, ...]: frame 0 = spare (0+10=10). Frame 1 starts with 5. Score for frame 0 = 10 + 5 = 15. My score() handles this correctly because it looks at rolls[i] + rolls[i+1] == 10 (spare) and adds rolls[i+2].

But the issue is: is [0, 10] a valid sequence? Yes! It's a spare. 0 pins on first roll, 10 pins on second roll = 10 total = spare. That's valid.

Wait, but can you knock down 10 pins on the second roll? Yes, if the first roll knocked down 0, there are still 10 pins standing, so you can knock down 10 on the second roll. That's a spare. Valid.

OK so [0, 10] is fine. Let me reconsider my earlier concern. rolls = [0, 10, 5]:
- Frame 0: rolls[0]=0, rolls[1]=10, sum=10, spare. Score = 10 + rolls[2] = 10 + 5 = 15.
- Frame 1: rolls[2]=5, rolls[3]=? ...

So the third roll (5) is the first roll of frame 1. My validation treats it as first roll of frame 1 (frame=1, i=2, len(rolls)-i = 3-2 = 1... wait).

Hold on, let me recompute. After adding [0, 10], rolls = [0, 10]. Now adding 5 (third roll). Before adding, rolls = [0, 10] (2 elements).
`_validate(5)`:
- frame detection: frame=1, i=2 (as computed above).
- frame=1 < 9, normal frame. len(rolls) - i = 2 - 2 = 0. First roll of frame 1. No constraint. Append 5. rolls = [0, 10, 5].

Good, that's correct. The 5 is the first roll of frame 1.

Now what about [5, 5, 10]? Frame 0 = spare (5+5=10). Frame 1 starts with 10 (strike). Adding the 10 (third roll). Before: rolls = [5, 5].
`_validate(10)`:
- frame detection: frame=0, i=0: rolls[0]=5, i+1=1 < 2, i=2, frame=1. frame=1, i=2, i < 2 False, exit. frame=1, i=2.
- frame=1 < 9, normal. len(rolls) - i = 2 - 2 = 0. First roll of frame 1. No constraint. Append 10. rolls = [5, 5, 10].

Score: frame 0 = spare, 10 + rolls[2] = 10 + 10 = 20. Frame 1 = strike, 10 + rolls[3] + rolls[4]. Good.

OK now what about a genuinely invalid case in a normal frame: [5, 6]. Adding 6 as second roll. Before: rolls = [5].
`_validate(6)`:
- frame detection: frame=0, i=0: rolls[0]=5 != 10, i+1=1 < 1? No (len=1). else: break. frame=0, i=0.
- frame=0 < 9, normal. len(rolls) - i = 1 - 0 = 1. Second roll. rolls[0] + pins = 5 + 6 = 11 > 10. Raise error. 

Now, what about the edge case where first roll is 10 in a normal frame, but then we try to add a second roll? rolls = [10]. Adding a second roll.
`_validate`:
- frame detection: frame=0, i=0: rolls[0]=10, i=1, frame=1. frame=1, i=1, i < 1 False, exit. frame=1, i=1.
- frame=1 < 9, normal. len(rolls) - i = 1 - 1 = 0. First roll of frame 1. No constraint. Append.

Good, so after a strike, the next roll is treated as the first roll of the next frame. No "second roll" constraint. Correct.

Now, one concern: what if someone rolls 11 pins? Range check catches it: pins > 10 raises. Good.

What about negative pins? pins < 0 raises. Good.

Now let me also double check: the range check happens before the frame logic. In my `_validate`, I check range first. Good.

Let me now also reconsider the `_is_complete` and whether score() works.

Actually, I realize there might be an issue with `_is_complete` when the game is mid-tenth-frame but has enough rolls. Let me re-examine.

Actually `_is_complete` and the frame detection in `_validate` are essentially the same logic. Let me make sure they're consistent.

Hmm, wait. There's a subtle issue with `_is_complete`. Let me reconsider the case where we're in the tenth frame.

Let me reconsider: after frames 1-9 complete (9 frames, using 9-18 rolls), we're in the tenth frame. The frame detection loop runs `while frame < 9 and i < len(rolls)`. After processing 9 frames, frame=9, loop exits. Then in `_is_complete`, I check the tenth frame rolls.

But what if there are fewer than 9 frames processed because we're mid-way? Then frame < 9, return False. Good.

Let me also handle the case where `_frame_start(9)` might go out of bounds. In `_validate_tenth` and `_is_complete`, I call `_frame_start(9)`. This iterates through frames 0-8. If there aren't enough rolls, it might fail. But `_validate_tenth` is only called when frame == 9 (in `_validate`), which means 9 frames were processed, so there are enough rolls. And `_is_complete` calls `_frame_start(9)` only when frame == 9. So it should be safe.

Wait, but in `_frame_start`, I access `rolls[start]`. If start goes out of bounds... Let me check. For frame 0-8, each frame uses at least 1 roll. So after 9 frames, start <= 18. And we have at least 9 rolls (one per frame). Actually, if all 9 frames are strikes, start = 9 after processing, and we need rolls[0..8] to exist. Since we have at least 9 rolls (frame==9 means we processed 9 frames), rolls[0..8] exist. Good.

Hmm wait, actually let me reconsider. In `_validate`, the frame detection loop ensures that when frame reaches 9, we've processed 9 complete frames. Each complete frame has at least 1 roll (strike) or 2 rolls. So there are at least 9 rolls. `_frame_start(9)` accesses rolls[start] for start in 0..8 (during iteration), which exist. Good.

Let me also reconsider: what if the game has exactly 9 frames of strikes (9 rolls) and then we're checking the tenth frame? rolls = [10]*9. `_is_complete`:
- frame detection: frame=0,i=0: rolls[0]=10, i=1, frame=1. ... frame=8, i=8: rolls[8]=10, i=9, frame=9. Loop exits. frame=9, i=9.
- frame == 9. start = _frame_start(9) = 9. tenth = rolls[9:] = [] (empty). len(tenth) < 2, return False. Good, game not complete.

Now add tenth frame first roll (strike). rolls = [10]*10.
`_validate`:
- frame detection: frame=9, i=9.
- `_validate_tenth`:
  - start=9. tenth = rolls[9:] = [10]. len==1. r0=10 != 10? No, r0 == 10. So the check `if r0 != 1

Time is up. Stop thinking and write the final answer now.