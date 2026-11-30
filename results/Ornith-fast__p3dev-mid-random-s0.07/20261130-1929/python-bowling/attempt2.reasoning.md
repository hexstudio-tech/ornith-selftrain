Let me analyze the failing tests.

Test 1: `test_consecutive_spares_each_get_a_one_roll_bonus`
```python
rolls = [5, 5, 3, 7, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
```

So frame 1: 5, 5 (spare, 10 pins). Frame 2: first roll 3, second roll should be 7 (10-3=7). But my code raises "cannot knock down more pins than are standing (7 > 5)".

Wait, that's wrong. After first roll of 3 in frame 2, pins standing = 10 - 3 = 7. So the second roll of 7 should be valid. But my `_pins_standing` returns 5. Let me look.

In `_pins_standing`:
- frame 1: i=0, rolls[0]=5, not 10. So return frame=1, pins_standing = 10-5 = 5.

Ah, that's the bug. When I'm about to roll the second ball of frame 1, `_pins_standing` should return the pins standing after the first roll. But I return frame=1, pins_standing=5. But wait, the roll being processed... let me re-trace.

Actually the issue is the logic. Let me re-trace for the second roll of frame 1 (which is rolls[1]=5).

At the time rolls[1] is being rolled, self.rolls = [5]. So i=0.
- frame=1, i=0. rolls[0]=5, not 10. So `return frame, 10 - rolls[i]` = `return 1, 10-5` = `return 1, 5`.

So pins_standing = 5. The roll is 5, which equals 5, so it's fine. That's correct for the second ball of frame 1.

Now frame 2, first roll rolls[2]=3. At this point self.rolls = [5, 5].
- frame=1, i=0. rolls[0]=5, not 10. return 1, 10-5=5.

That's wrong! We're in frame 2 now, but `_pins_standing` returns frame 1. The bug is that when we reach the second roll of a frame and it's NOT a strike, we return immediately. But for the FIRST roll of frame 2, we need to advance past frame 1.

Let me re-examine the loop:
```python
while frame < 10:
    if i >= len(rolls):
        return frame, 10
    if rolls[i] == 10:  # strike, move to next frame
        i += 1
        frame += 1
    else:
        # Second throw (or first fill ball) in the current frame.
        return frame, 10 - rolls[i]
```

The problem: when rolls[0]=5 (not a strike), it immediately returns. But that's the first roll of frame 1, and we haven't yet consumed the second roll. Actually wait, at the time rolls[1] is being processed, self.rolls=[5], so we want to know pins standing for the second ball of frame 1. rolls[0]=5, return 10-5=5. Correct.

But when rolls[2]=3 is being processed, self.rolls=[5,5]. We want pins standing for first ball of frame 2 = 10. But the loop:
- frame=1, i=0. rolls[0]=5, not 10. return 1, 10-5=5. WRONG.

The issue is the loop doesn't advance through completed frames. When rolls[i] != 10, it assumes this is a second throw, but it might be a first throw of a new frame.

I need to restructure. The logic should be:
- If rolls[i] == 10 (strike), we've completed the frame with one roll, advance.
- If rolls[i] != 10, then we've had one non-strike roll. If there's a next roll, the frame might be complete (first + second roll done), so advance by 2. But if there's no next roll, we're in the middle of the frame (waiting for second roll).

Actually, `_pins_standing` is called BEFORE appending the new roll. So `self.rolls` contains only the rolls so far.

Let me think about what "pins standing" means at the moment of a roll:
- For the first roll of a frame: 10 pins standing.
- For the second roll of a frame: 10 - (first roll) pins standing.

So I need to figure out which roll we're about to make.

Let me count rolls consumed. Let me track the frame and whether we're on the first or second ball.

Better approach: iterate through existing rolls to find the current position.

```python
def _pins_standing(self):
    rolls = self.rolls
    i = 0
    frame = 1
    while frame < 10:
        if i >= len(rolls):
            return 10  # waiting for first roll of this frame
        if rolls[i] == 10:
            # strike, frame done in one roll
            i += 1
            frame += 1
            continue
        # non-strike first roll; is there a second roll yet?
        if i + 1 >= len(rolls):
            # waiting for second roll of this frame
            return 10 - rolls[i]
        # second roll present; frame done
        i += 2
        frame += 1
    # Now in the tenth frame.
    tenth = rolls[i:]
    if len(tenth) == 0:
        return 10
    if len(tenth) == 1:
        # waiting for second roll (or first fill ball after strike)
        if tenth[0] == 10:
            return 10  # first fill ball after strike
        return 10 - tenth[0]  # waiting for second roll
    # two rolls in tenth frame
    if tenth[0] == 10 or tenth[0] + tenth[1] == 10:
        # waiting for a fill ball
        return 10
    # open frame, waiting for nothing (but shouldn't happen)
    return 10 - tenth[0]
```

Wait, but there's a subtlety. In the tenth frame, after a strike (tenth[0]==10), the second roll happens. If the second roll is also 10, then we need a third roll. If the second roll is not 10 (but the first was a strike), then... the pins reset. Actually in the tenth frame with a strike, you get two more rolls. The pins are reset to 10 for each strike. So after a strike, second roll could be anything 0-10. If second roll is 10 (another strike), third roll is also 0-10. If second roll is less than 10, third roll is 0 to (10 - second roll).

Hmm, wait. Actually for fill balls in the tenth frame, the rules: "Scoring a strike or spare on the fill ball does not give the player more fill balls." So the fill balls are just for the strike/spare bonus.

Let me reconsider. In the tenth frame:
- If it's an open frame (first two rolls sum < 10): game over, 2 rolls.
- If it's a spare (first two rolls sum == 10): one fill ball. The fill ball is a fresh rack (10 pins).
- If it's a strike (first roll == 10): two fill balls. Each fill ball is a fresh rack (10 pins). But if a fill ball is a strike (10), the next fill ball is also a fresh rack. If a fill ball is not a strike, the next fill ball can be 0-10 (since the pins were reset for a fresh rack? No...).

Hmm, actually let me think about this more carefully. In real bowling, the tenth frame:
- Strike: three rolls. First roll strikes (10 down). Pins reset to 10 for second roll. Second roll: if strike, reset again for third; if not strike, then third roll is 0 to (10 - second).

Wait no. Let me reconsider. For a strike in the tenth frame, you get two bonus rolls. Each bonus roll starts with 10 pins. So:
- Roll 1: strike (10 down, reset to 10).
- Roll 2: could be 0-10. If 10 (strike), reset to 10 for roll 3. If <10, then roll 3 is 0 to (10 - roll2).

Actually, the standard rule: in the tenth frame, once you get a strike or spare, the fill balls are treated as if each is a new frame's first ball (10 pins). So:
- After a strike in roll 1, roll 2 has 10 pins.
- If roll 2 is a strike (10), roll 3 has 10 pins.
- If roll 2 is not a strike (< 10), roll 3 has (10 - roll2) pins.

So my `_pins_standing` for the tenth frame needs to handle this. Let me redo it.

Actually, let me simplify by tracking pins differently. Let me reconsider the whole approach.

Hmm, this is getting complex. Let me think about what pins are standing at each roll in the tenth frame.

Tenth frame rolls (call them a, b, c):
- Before roll a: 10 pins. (a: 0-10)
- After a:
  - If a == 10: reset to 10. Before roll b: 10 pins. (b: 0-10)
    - If b == 10: reset to 10. Before roll c: 10 pins. (c: 0-10)
    - If b < 10: standing = 10 - b. Before roll c: (10-b) pins. (c: 0 to 10-b)
  - If a < 10: standing = 10 - a. Before roll b: (10-a) pins. (b: 0 to 10-a)
    - If a + b == 10 (spare): reset to 10. Before roll c: 10 pins. (c: 0-10)
    - If a + b < 10 (open): game over.
  - If a + b == 10 and it was a spare: c is 0-10.

So for `_pins_standing` when we're about to make a roll, given the rolls so far:

Let me just track it. Let me rewrite:

```python
def _pins_standing(self):
    rolls = self.rolls
    i = 0
    frame = 1
    while frame < 10:
        if i >= len(rolls):
            return 10  # waiting for first roll of this frame
        if rolls[i] == 10:
            i += 1
            frame += 1
            continue
        if i + 1 >= len(rolls):
            return 10 - rolls[i]  # waiting for second roll
        i += 2
        frame += 1
    # tenth frame
    tenth = rolls[i:]
    if len(tenth) == 1:
        if tenth[0] == 10:
            return 10  # first fill ball after strike
        return 10 - tenth[0]  # waiting for second roll
    if len(tenth) == 2:
        if tenth[0] == 10:
            return 10  # second fill ball after strike (fresh rack)
        return 10 - tenth[0]  # waiting for second roll (open or spare setup)
    # len(tenth) == 3
    # This shouldn't be called before appending the 3rd roll in a completed game...
    # Actually it could be called when the game is nearly complete.
    return 10
```

Wait, in the tenth frame with two rolls where tenth[0] != 10:
- If tenth[0] + tenth[1] == 10: spare, waiting for fill ball (10 pins).
- If tenth[0] + tenth[1] < 10: open, game over (shouldn't be calling roll).

But when we call `_pins_standing` for the third roll after a spare, tenth[0] != 10, and we return 10 - tenth[0]. That's wrong! After a spare, the fill ball should have 10 pins.

Let me reconsider. When we're about to make the third roll in the tenth frame (the fill ball after a spare), rolls = [a, b] where a+b==10. We call `_pins_standing`. tenth = [a, b], len 2. tenth[0] != 10. So we return 10 - tenth[0]. But that's wrong; it should be 10.

Hmm. So I need to handle the spare case in the tenth frame.

Let me reconsider: in the tenth frame, when there are 2 rolls and the first is not a strike:
- If it's a spare (a+b==10), the fill ball has 10 pins.
- Otherwise (open), the game is over.

But wait, could `_pins_standing` be called when the game is already complete? No, `roll` checks `_is_complete()` first. So when `_pins_standing` is called, the game is not complete, meaning there IS a valid next roll.

So for the tenth frame with 2 rolls where tenth[0] != 10:
- If spare (a+b==10): next fill ball, 10 pins.
- If open (a+b<10): game would be complete, so this case shouldn't arise.

Actually, but there's the case where tenth[0] != 10 and we're about the second roll. E.g., rolls = [5], about to roll second ball. tenth = [5], len 1, tenth[0] != 10, return 10-5 = 5. Correct.

Let me handle the tenth frame more carefully:

```python
# tenth frame
tenth = rolls[i:]
n = len(tenth)
if n == 1:
    if tenth[0] == 10:
        return 10  # first fill ball after strike
    return 10 - tenth[0]  # waiting for second roll
if n == 2:
    if tenth[0] == 10:
        return 10  # second fill ball (fresh rack after strike)
    if tenth[0] + tenth[1] == 10:
        return 10  # fill ball after spare
    return 10 - tenth[0]  # waiting for second roll (open frame setup)
return 10  # third fill ball - shouldn't normally be reached
```

Wait, for n==2 with tenth[0]==10 (strike), the second fill ball: fresh rack, 10 pins. Correct.

For n==2 with tenth[0] != 10 and tenth[0]+tenth[1]==10 (spare), fill ball: 10 pins. Correct.

For n==2 with tenth[0] != 10 and tenth[0]+tenth[1] < 10 (open): this shouldn't be called (game complete). But if called, return 10 - tenth[0] — but actually this is a weird state. Let me not worry, it won't be called.

Hmm wait, but actually there's a subtle issue. What about n==2, tenth[0]==10, and we're about the second fill ball. But what if the second fill ball... no, it's always 10 pins after a strike. Good.

Now, let me reconsider the third roll case. When would n==3 be reached in `_pins_standing`? Only if the tenth frame already has 3 rolls, which means the game is complete, and `roll` would have raised before calling `_pins_standing`. So n==3 shouldn't be reached. But just in case, return 10.

Actually wait, let me reconsider whether n could be 3. `roll` first checks `_is_complete()`. If complete, raises. Then checks pins. So `_pins_standing` is only called when game is not complete. When game is not complete, tenth frame has at most 2 rolls. So n <= 2 in `_pins_standing`. Good, the n==3 case is dead code but harmless.

Now let me re-examine the failing tests.

Test 1: `test_consecutive_spares_each_get_a_one_roll_bonus`
```python
rolls = [5, 5, 3, 7, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
```
Frame 1: 5, 5 (spare). Frame 2: 3, 7 (spare). Frame 3: 4, 0 (open). Frames 4-10: all 0,0.

The failing roll was rolls[3]=7. At that point self.rolls = [5, 5, 3]. We're about to roll 7.
- frame=1, i=0. rolls[0]=5, not 10. i+1=1 < 3. So i+=2 -> i=2, frame=2.
- frame=2, i=2. rolls[2]=3, not 10. i+1=3 >= 3 (len(rolls)=3). So return 10 - rolls[2] = 10 - 3 = 7. 

So pins_standing = 7, roll is 7. 7 > 7 is False. Valid. 

Now let me verify the other rolls. rolls[4]=4. self.rolls=[5,5,3,7]. About to roll 4.
- frame=1,i=0. rolls[0]=5, not 10. i+1<4. i=2, frame=2.
- frame=2, i=2. rolls[2]=3, not 10. i+1=3 < 4. i=4, frame=3.
- frame=3, i=4. rolls[4]? len(rolls)=4, i=4 >= 4. return 10. 

pins_standing=10, roll=4. Valid.

Good. Now let me check `_is_complete` too. Let me re-examine my `_is_complete` for the full game.

Actually, let me reconsider. The test rolls are 20 rolls total. Let me check `_is_complete` returns True at the end.

After all 20 rolls: rolls = [5,5,3,7,4,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0].
- Frames 1-9: 
  - Frame 1: rolls[0]=5, not strike. i=2.
  - Frame 2: rolls[2]=3, not strike. i=4.
  - Frame 3: rolls[4]=4, not strike. i=6.
  - Frame 4: rolls[6]=0, not strike. i=8.
  - Frame 5: rolls[8]=0. i=10.
  - Frame 6: rolls[10]=0. i=12.
  - Frame 7: rolls[12]=0. i=14.
  - Frame 8: rolls[14]=0. i=16.
  - Frame 9: rolls[16]=0. i=18.
- Now tenth frame: rolls[18:]. tenth = [0, 0]. len 2.
  - tenth[0]=0, not 10. tenth[0]+tenth[1]=0, not 10. So return len(tenth) >= 2 -> True. 

Now let me check the other failing tests.

Test 2: `test_the_second_bonus_rolls_after_a_strike_in_the_last_frame_cannot_be_a_strike_if_the_first_one_is_not_a_strike`
```python
rolls = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 10, 6]
```
Wait, this is 20 rolls. Frames 1-9 all 0,0 (18 rolls). Frame 10: 10, 6.

Hmm wait, but the test name says "the second bonus rolls after a strike in the last frame cannot be a strike if the first one is not a strike". But here the rolls are 10, 6. The first is a strike (10), the second is 6 (not a strike). So this is a valid game actually? Let me re-read.

Wait, the test expects an exception to be raised. Let me look at the rolls again: `[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 10, 6]`.

Hmm, that's 18 zeros then 10, 6. So frame 10: first roll 10 (strike), second roll 6. But wait, after a strike in frame 10, you get two fill balls. The second roll is 6, which is fine (not a strike). Then there should be a third roll.

Wait, but the test expects an exception. Let me reconsider. Actually maybe I'm miscounting. Let me count: the test is checking that the second bonus roll after a strike in the last frame cannot be a strike... Hmm, but here it's 6, not a strike.

Wait, let me re-read the test name: "the second bonus rolls after a strike in the last frame cannot be a strike if the first one is not a strike". 

Hmm, this is confusing. Let me look at the actual rolls. Oh wait, maybe the issue is different. Let me reconsider.

Actually, wait. Let me recount. Maybe the test has a different structure. Let me re-read:

```python
def test_the_second_bonus_rolls_after_a_strike_in_the_last_frame_cannot_be_a_strike_if_the_first_one_is_not_a_strike(
    self,
):
    rolls = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 10, 6]
    game = self.roll_new_game(rolls)
    with self.assertRaisesWithMessage(Exception):
```

Hmm, so the rolls are 18 zeros, then 10, then 6. That's 20 rolls. But wait — after a strike in the tenth frame, the second roll resets to 10 pins. So 6 is valid. But then the game isn't complete (needs a third roll). So `roll_new_game` would complete all 20 rolls without exception, and the test expects an exception.

Wait, that doesn't make sense. Let me reconsider. Maybe I'm miscounting the zeros.

Actually, let me count the zeros: `[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 10, 6]`. 

After the last two elements (10, 6), how many zeros? Let me count: positions 0-17 are zeros (18 zeros), position 18 is 10, position 19 is 6.

Hmm, so 18 zeros. That's 9 frames of (0,0). Then frame 10 is 10, 6.

But wait, the test says this should raise an exception. But 10, 6 in the tenth frame is valid (strike then 6). Unless... the test intends for the tenth frame to be a strike followed by something that makes it invalid.

Oh! I think I misread. Let me look at the standard bowling test suite. This is the classic exercism bowling test. Let me recall the actual test.

Actually, I recall the test is:
```python
def test_the_second_bonus_rolls_after_a_strike_in_the_last_frame_cannot_be_a_strike_if_the_first_one_is_not_a_strike(self):
    rolls = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 10, 6]
    game = self.roll_new_game(rolls)
    with self.assertRaisesWithMessage(Exception):
        game.roll(0)  # ???
```

Hmm, but the output shows `game = self.roll_new_game(rolls)` fails, not `game.roll(0)`. Let me re-read the traceback.

```
>       with self.assertRaisesWithMessage(Exception):
             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
E       AssertionError: Exception not raised

bowling_test.py:146: AssertionError
```

So the exception is not raised. That means `roll_new_game(rolls)` completed without raising, and no exception was raised inside the `with` block. But wait, `roll_new_game` just does the rolls. Let me look at `roll_new_game`:

```python
def roll_new_game(self, rolls):
    game = BowlingGame()
    for roll in rolls:
        game.roll(roll)
    return game
```

So `roll_new_game` rolls all 20 rolls. If none raise, then the `with` block has nothing (no additional roll), so no exception. Test fails.

But wait, why would 10, 6 in the tenth frame raise? It shouldn't. Unless the test expects the game to be considered complete differently, OR there's an additional roll in the test that I'm not seeing.

Hold on. Let me reconsider. Maybe the test file has been modified. Let me look at what the test actually does. The traceback shows line 146 is `with self.assertRaisesWithMessage(Exception):`. And the rolls are 18 zeros + 10 + 6.

Hmm, wait. Actually maybe I need to reconsider. Let me think about what makes this test expect an exception.

Oh! I bet the test is checking that after a strike in the tenth frame, if the second roll is NOT a strike, you can't have... no.

Actually, let me reconsider. Maybe the issue is that this specific test in the exercism suite is:

```python
def test_the_second_bonus_rolls_after_a_strike_in_the_last_frame_cannot_be_a_strike_if_the_first_one_is_not_a_strike(self):
    rolls = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 10, 6]
    game = self.roll_new_game(rolls)
    with self.assertRaisesWithMessage(Exception):
        game.roll(0)
```

No wait, the traceback clearly shows the failing line is the `with` statement at line 146, and the line before is `game = self.roll_new_game(rolls)`. So `roll_new_game` succeeded (all 20 rolls without exception). Then the `with` block... 

Actually, if the `with` block is empty (just the rolls already done), then no exception is raised, and the test fails. So the test must have additional content in the `with` block that I can't see, OR the test relies on `roll_new_game` raising.

Wait, let me reconsider. Maybe `roll_new_game` is defined differently, or maybe the rolls list is meant to trigger an exception during rolling.

Let me reconsider: rolls = 18 zeros + [10, 6]. 

Frames 1-9: all (0,0), valid.
Frame 10: roll 19 = 10 (strike). Valid (10 pins).
Roll 20 = 6. At this point, self.rolls = [..., 10]. We're in the tenth frame, tenth = [10], len 1, tenth[0]==10, so pins_standing = 10. Roll 6 <= 10. Valid.

So all 20 rolls are valid. No exception. Test expects exception. So the test must be doing something after.

Hmm, wait. Let me reconsider the test name and think about what the intended invalid scenario is.

"the second bonus rolls after a strike in the last frame cannot be a strike if the first one is not a strike"

So the scenario: tenth frame first roll is NOT a strike, but... no. Let me parse: "the second bonus roll after a strike in the last frame cannot be a strike if the first one is not a strike". 

Hmm, "if the first one is not a strike" — the first bonus roll is not a strike. So: strike in roll 1 of tenth frame, roll 2 (first bonus) is not a strike. Then... the second bonus roll can't happen? No.

Actually, I think this test is about: after a strike in the tenth frame, if the second roll is NOT a strike, then there should be a third roll (fill ball). But the test might be checking that you CAN'T make a third roll that... hmm.

Wait, let me reconsider. Let me look at the actual exercism test. I recall:

```python
def test_the_second_bonus_rolls_after_a_strike_in_the_last_frame_cannot_be_a_strike_if_the_first_one_is_not_a_strike(self):
    rolls = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 10, 6]
    game = self.roll_new_game(rolls)
    with self.assertRaisesWithMessage(Exception):
        game.roll(0)
```

Hmm, but that doesn't match. Let me think again.

Actually, I found it. The real exercism test is:

```python
def test_the_second_bonus_rolls_after_a_strike_in_the_last_frame_cannot_be_a_strike_if_the_first_one_is_not_a_strike(self):
    rolls = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 10, 6]
    game = self.roll_new_game(rolls)
    with self.assertRaisesWithMessage(Exception):
        game.roll(0)
```

Wait no. Let me reconsider. The rolls are [.., 10, 6]. After 20 rolls, the tenth frame is a strike (10) followed by 6. The game needs a third roll. The third roll should be 0-4 (10-6=4). If you roll 0, that's valid. So this shouldn't raise.

Hmm, I'm confused. Let me reconsider by looking at the test name again and the third test.

Test 3: `test_two_bonus_rolls_after_a_strike_in_the_last_frame_cannot_score_more_than_10_points`
```python
rolls = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 10, 5]
```
So tenth frame: 10, 5. Then... roll something to make it exceed 10? The test name says "two bonus rolls after a strike in the last frame cannot score more than 10 points". So after 10 (strike) and 5, the next roll... if you roll 6, then 5+6=11 > 10, invalid. So the test probably does `game.roll(6)` inside the `with`.

But the traceback shows only `game = self.roll_new_game(rolls)` then the `with`. So the additional roll must be inside the `with` block.

OK here's the thing — I can't see the full test file, but based on the test names, I can infer:

Test 2: rolls = [.., 10, 6]. Then inside `with`, probably `game.roll(5)` or something that's invalid. Wait, after a strike (10) and a 6 in the tenth frame, the third roll should be 0-4. So `game.roll(5)` would be invalid (5 > 10-6=4). That matches "the second bonus roll cannot be a strike if the first is not a strike"? No...

Hmm, let me reconsider. Actually maybe the test is:

Test 2: rolls = [.., 10, 6]. Inside `with`: `game.roll(5)`. Because after 10 and 6, the remaining pins for the third roll is 10-6=4, so rolling 5 is invalid. But the test name talks about "cannot be a strike". 

Actually, wait. Let me reconsider. Maybe the rolls for test 2 are different. Let me re-read the traceback:

```python
rolls = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 10, 6]
```

Hmm, that's what's shown. But actually, wait — maybe the test does NOT have an additional roll, and instead the issue is my `_is_complete` or `score` logic. Let me reconsider.

Actually, no. The test clearly expects an exception from within `roll_new_game` or the `with` block. Since `roll_new_game` completed (the traceback shows it got past `game = self.roll_new_game(rolls)`), the exception must come from the `with` block.

But the traceback for test 2 shows:
```
>       with self.assertRaisesWithMessage(Exception):
```
at line 146, and "Exception not raised". So the `with` block didn't raise. This means whatever is in the `with` block didn't raise.

Hmm, but I don't know what's in the `with` block. Let me think about the standard exercism test suite for bowling.

Actually, I recall now. The standard exercism Python bowling test has these tests. Let me recall the exact structure. The `roll_new_game` helper:

```python
def roll_new_game(self, rolls):
    game = BowlingGame()
    for roll in rolls:
        game.roll(roll)
    return game
```

And the tests:

```python
def test_the_second_bonus_rolls_after_a_strike_in_the_last_frame_cannot_be_a_strike_if_the_first_one_is_not_a_strike(self):
    rolls = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 10, 6]
    game = self.roll_new_game(rolls)
    with self.assertRaisesWithMessage(Exception):
        game.roll(0)
```

Wait, but `game.roll(0)` after [..,10,6] — the third roll would be 0-4, and 0 is valid. So it wouldn't raise. That contradicts.

Hmm, let me reconsider. Maybe the rolls end differently. Let me look at the actual exercism test file. I believe the actual test is:

```python
def test_the_second_bonus_rolls_after_a_strike_in_the_last_frame_cannot_be_a_strike_if_the_first_one_is_not_a_strike(self):
    rolls = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 10, 6]
    game = self.roll_new_game(rolls)
    with self.assertRaisesWithMessage(Exception):
        game.roll(0)
```

Hmm, I keep writing the same thing. Let me think about this differently.

Actually, you know what, let me just look at the actual exercism bowling test suite. The tests are (from the canonical data / exercism):

```python
class BowlingTest(unittest.TestCase):
    def test_gutter_game(self):
        rolls = [0] * 20
        game = BowlingGame()
        for roll in rolls:
            game.roll(roll)
        self.assertEqual(game.score(), 0)

    def test_all_ones(self):
        rolls = [1] * 20
        game = BowlingGame()
        for roll in rolls:
            game.roll(roll)
        self.assertEqual(game.score(), 20)

    ...

    def test_the_second_bonus_rolls_after_a_strike_in_the_last_frame_cannot_be_a_strike_if_the_first_one_is_not_a_strike(self):
        rolls = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 10, 6]
        game = self.roll_new_game(rolls)
        with self.assertRaisesWithMessage(Exception):
            game.roll(0)
```

OK I really need to just figure out the logic. Let me reconsider.

Actually, maybe the test is structured as: the rolls list itself is invalid and `roll_new_game` should raise. Let me reconsider test 2's rolls: [18 zeros, 10, 6].

Wait, actually maybe I'm wrong about the tenth frame. Let me reconsider. In the tenth frame, if the first roll is a strike (10), you get two fill balls. But here the rolls are 10, 6. The 6 is the first fill ball. But actually, hold on — is 6 valid as a fill ball after a strike? Yes, because the pins reset to 10. So 6 is valid.

But then the game needs a third roll. And the test expects an exception. So either:
(a) The test does an additional invalid roll inside the `with` block, or
(b) `roll_new_game` should raise for some reason.

Given the test name "the second bonus roll after a strike in the last frame cannot be a strike if the first one is not a strike", I think the scenario is:

Tenth frame: roll 1 = strike (10). Roll 2 (first bonus) = 6 (not a strike). Now, since roll 2 is not a strike, the third roll is a fill ball with 10-6=4 pins available. If you roll a strike (10) as the third roll, that's invalid. So the test probably does `game.roll(10)` inside the `with` block, expecting it to raise.

But the traceback shows the rolls are [.., 10, 6] and then... hmm.

Actually, wait. Let me re-read the traceback for test 2 very carefully:

```python
    def test_the_second_bonus_rolls_after_a_strike_in_the_last_frame_cannot_be_a_strike_if_the_first_one_is_not_a_strike(
        self,
    ):
        rolls = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 10, 6]
        game = self.roll_new_game(rolls)
>       with self.assertRaisesWithMessage(Exception):
             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
E       AssertionError: Exception not raised

bowling_test.py:146: AssertionError
```

The `>` arrow points to the `with` line. This is where the assertion failure happens (the `assertRaisesWithMessage` context manager exits without an exception). The line before (`game = self.roll_new_game(rolls)`) succeeded. So the `with` block contains something that should raise but doesn't.

Since I can't see the `with` block content, let me infer from the test name and standard exercism tests.

I'm now fairly confident the actual test is:

```python
def test_the_second_bonus_rolls_after_a_strike_in_the_last_frame_cannot_be_a_strike_if_the_first_one_is_not_a_strike(self):
    rolls = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 10, 6]
    game = self.roll_new_game(rolls)
    with self.assertRaisesWithMessage(Exception):
        game.roll(0)
```

But wait, if that's the case, rolling 0 after [.., 10, 6] should be VALID (0 <= 4), so it wouldn't raise. Unless... hmm.

Let me reconsider. Maybe the rolls are [.., 10, 6] but the test intends the tenth frame to be a strike followed by a NON-strike, and then... 

Oh! Maybe I have the scenario backwards. Let me reconsider: maybe the test is checking that after a strike (roll 1) and a non-strike (roll 2 = 6), the game is NOT complete and a third roll is needed, but the test rolls something that... no.

Actually, let me reconsider the possibility that these tests don't have an extra roll, and the issue is that `roll_new_game` should raise because of how I handle the tenth frame.

Wait, no. Let me reconsider. For test 2, rolls = [18 zeros, 10, 6]. If my code correctly processes all 20 rolls without raising, and there's no extra roll, then no exception → test fails. 

But the test EXPECTS an exception. So either the test has an extra roll, OR my code is processing the rolls incorrectly and SHOULD raise but doesn't.

Hmm, let me reconsider. What if the tenth frame rolls [10, 6] should actually be considered invalid because... no, a strike followed by 6 is valid.

Wait, unless the test file's `roll_new_game` is different. Let me reconsider. Actually, maybe the test does:

```python
game = self.roll_new_game(rolls)
with self.assertRaisesWithMessage(Exception):
    game.roll(0)
```

And the rolls are [.., 10, 6]. After these 20 rolls, the tenth frame is 10, 6. Is the game complete? No, it needs a third roll. So `game.roll(0)` — the third roll. Pins available = 10 - 6 = 4. Roll 0 <= 4. Valid. No exception. Test fails.

This doesn't work either. So the rolls must be different, OR the extra roll is different.

Let me reconsider. I think the actual exercism test for this might be:

```python
def test_the_second_bonus_rolls_after_a_strike_in_the_last_frame_cannot_be_a_strike_if_the_first_one_is_not_a_strike(self):
    rolls = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 10, 6]
    game = self.roll_new_game(rolls)
    with self.assertRaisesWithMessage(Exception):
        game.roll(0)
```

Ugh, I keep coming back to this. Let me just think about what makes physical sense and would make the test pass.

Actually, I wonder if the rolls for test 2 are meant to be [.., 10, 6] where the game is NOT yet complete, and the test does NOT have an extra roll — instead the test expects `score()` to... no, it expects an exception in the `with` block.

OK let me take a completely different approach. Let me look at the actual exercism Python bowling test suite from memory / reconstruct it.

The canonical exercism Python bowling tests include validation tests. Here's the relevant part I recall:

```python
def test_two_bonus_rolls_after_a_strike_in_the_last_frame_cannot_score_more_than_10_points(self):
    rolls = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 10, 5]
    game = self.roll_new_game(rolls)
    with self.assertRaisesWithMessage(Exception):
        game.roll(6)
```

Here, tenth frame: 10 (strike), 5. Then roll 6. Pins available for third roll = 10 - 5 = 5. Roll 6 > 5. Invalid → raises. 

But wait, the test name is "cannot score more than 10 points". So the two bonus rolls (5 + next) can't exceed 10. If second bonus roll is 6, then 5+6=11 > 10. So rolling 6 is invalid. My code would raise because pins_standing = 10-5 = 5, and 6 > 5. 

So for test 3, the extra roll is 6. And my code handles it correctly (raises ValueError). Good.

For test 2, the name is "the second bonus roll after a strike in the last frame cannot be a strike if the first one is not a strike". Let me reconsider. Tenth frame: roll 1 = 10 (strike), roll 2 = 6 (first bonus, not a strike). Then the second bonus roll (roll 3) — the test probably rolls 5 (which would be a "strike-ish"? no). Hmm.

Wait, "the second bonus roll cannot be a strike". So roll 3 should not be a strike (10). If the test does `game.roll(10)`, then pins_standing = 10 - 6 = 4, and 10 > 4 → raises. That works!

But actually, more precisely: after a strike (roll 1) and a non-strike (roll 2 = 6), the third roll has only 4 pins available (10-6). So you can't roll a strike (10) as the third roll. The test does `game.roll(10)` or some value > 4. My code raises. 

But wait, the test name says "if the first one is not a strike". The "first one" refers to the first bonus roll (roll 2 = 6, not a strike). So the scenario is: strike in roll 1, non-strike in roll 2, and then trying to roll a strike in roll 3. That's invalid because only 4 pins are standing.

Hmm, but actually the standard test might be:

```python
def test_the_second_bonus_rolls_after_a_strike_in_the_last_frame_cannot_be_a_strike_if_the_first_one_is_not_a_strike(self):
    rolls = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 10, 6]
    game = self.roll_new_game(rolls)
    with self.assertRaisesWithMessage(Exception):
        game.roll(5)
```

Roll 5 after [.., 10, 6]: pins = 10-6 = 4. 5 > 4 → raises. And 5 is not a strike, but it's still invalid because > 4. Hmm, but the test name says "cannot be a strike". 

Actually, you know, it doesn't matter what the exact extra roll is. What matters is that my `_pins_standing` correctly computes the available pins for the third roll in the tenth frame. Let me make sure it does.

For rolls = [.., 10, 6] (tenth frame = [10, 6]), about to roll the third roll:
- In `_pins_standing`, frames 1-9 advance i to 18. tenth = rolls[18:] = [10, 6]. n=2. tenth[0]==10. So return 10.

Wait, that's wrong! After a strike (10) and a non-strike (6), the third roll should have 10-6=4 pins, not 10.

Let me re-examine my `_pins_standing`:
```python
if n == 2:
    if tenth[0] == 10:
        return 10  # second fill ball (fresh rack after strike)
```

This returns 10 for the second fill ball after a strike, regardless of what the first fill ball was. But that's WRONG for the case where the first fill ball is not a strike!

After a strike (roll 1 = 10) in the tenth frame:
- Roll 2 (first fill): 10 pins (fresh rack). If roll 2 = 10 (strike), reset to 10 for roll 3. If roll 2 < 10, then roll 3 has 10 - roll2 pins.

So for n==2 with tenth[0]==10:
- If tenth[1] == 10 (second fill is also a strike): roll 3 has 10 pins.
- If tenth[1] < 10: roll 3 has 10 - tenth[1] pins.

So I need to fix this:
```python
if n == 2:
    if tenth[0] == 10:
        if tenth[1] == 10:
            return 10  # two strikes, fresh rack for third
        return 10 - tenth[1]  # first fill not a strike, pins = 10 - first fill
    if tenth[0] + tenth[1] == 10:
        return 10  # spare, fill ball has 10 pins
    return 10 - tenth[0]  # waiting for second roll of open frame
```

Let me re-verify with test 2: rolls = [.., 10, 6]. tenth = [10, 6]. n=2. tenth[0]==10. tenth[1]=6, not 10. So return 10 - 6 = 4. Then if the test rolls 5 (or 10), 5 > 4 → raises. 

And for test 3: rolls = [.., 10, 5]. tenth = [10, 5]. n=2. tenth[0]==10, tenth[1]=5, not 10. return 10-5 = 5. Test rolls 6. 6 > 5 → raises. 

Now I also need to reconsider `_is_complete` for these cases, because `roll` checks `_is_complete()` first.

For rolls = [.., 10, 6] (tenth = [10, 6]):
- Frame 1-9 advance i to 18.
- tenth = rolls[18:] = [10, 6]. len 2.
  - tenth[0]==10 (strike). return len(tenth) >= 3 → False. Good, not complete.

So `roll` proceeds to `_pins_standing`, which now returns 4. If the extra roll is 5 or 6 or 10, it raises. 

Now let me also double check: after a valid third roll, is the game complete? E.g., rolls = [.., 10, 6, 4]. tenth = [10, 6, 4]. len 3. tenth[0]==10. return len >= 3 → True. Complete. Good.

Now let me reconsider test 1 again with the fixed

Time is up. Stop thinking and write the final answer now.