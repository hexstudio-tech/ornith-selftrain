The problem is my `_is_game_over()` method is incorrectly detecting the game as complete after 19 rolls in the tenth frame case.

Let me trace through the failing test:
`rolls = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 7, 3, 7]`

When rolling the 20th ball (value 7), the rolls so far are `[0, 0, ..., 0, 7, 3]` (19 rolls). The tenth frame rolls are `[7, 3]` which is a spare. My `_is_game_over` checks: `tenth = rolls[idx:]` = `[7, 3]`, `tenth[0] != 10`, so it returns `len(tenth) >= 2` which is True. So the game is considered over after only 20 rolls, but there should be a 21st fill ball.

The issue: a spare in the tenth frame requires a fill ball. So after 19 rolls ending in a spare, the game is NOT over.

Let me reconsider. After 19 rolls: frames 1-9 are all zeros (2 rolls each = 18 rolls), then tenth frame has `[7, 3]`. That's a spare. The game needs a 21st roll. So `_is_game_over` should return False.

My bug: for a spare/tenth frame with first ball not a strike, I return `len(tenth) >= 2`. But that's wrong because if the first two balls make a spare or strike, we need a third ball.

Let me fix `_is_game_over`:

For the tenth frame:
- If `tenth[0] == 10` (strike): need 3 balls total.
- If `tenth[0] + tenth[1] == 10` (spare): need 3 balls total.
- Otherwise (open): need 2 balls total.

So:
```python
tenth = rolls[idx:]
if not tenth:
    return False
if len(tenth) == 1:
    return False
if tenth[0] == 10:  # strike
    return len(tenth) >= 3
if tenth[0] + tenth[1] == 10:  # spare
    return len(tenth) >= 3
return len(tenth) >= 2  # open frame
```

Wait, but there's a subtlety. What if the tenth frame first ball is not a strike but the second ball hasn't been rolled yet? Then `len(tenth) == 1`, return False. Good.

Actually let me simplify. Let me reconsider the tenth frame logic:

```python
tenth = rolls[idx:]
if not tenth:
    return False
if tenth[0] == 10:  # strike in first ball
    return len(tenth) >= 3
return len(tenth) >= 2 and (tenth[0] + tenth[1] != 10 or len(tenth) >= 3)
```

Hmm, let me just write it clearly:

```python
tenth = rolls[idx:]
if not tenth:
    return False
if tenth[0] == 10:  # strike -> two fill balls
    return len(tenth) >= 3
if len(tenth) < 2:
    return False
if tenth[0] + tenth[1] == 10:  # spare -> one fill ball
    return len(tenth) >= 3
return len(tenth) >= 2  # open frame
```

This looks correct. Let me verify with the failing test:
- After 19 rolls ending in `[7, 3]`: `tenth = [7, 3]`, `tenth[0] != 10`, `len(tenth) >= 2`, `tenth[0] + tenth[1] == 10` (spare), so return `len(tenth) >= 3` = False. 

- After 20 rolls `[7, 3, 7]`: `tenth = [7, 3, 7]`, spare case, return `len(tenth) >= 3` = True. Game over. 

Now for the second failing test:
`rolls = [0, 0, ..., 0, 7, 3, 10]`
- After 19 rolls `[7, 3]`: spare, return False. Good.
- After 20 rolls `[7, 3, 10]`: `tenth = [7, 3, 10]`, spare case, return True. Game over. Good.

Third failing test:
`rolls = [0, 0, ..., 0, 7, 3, 2]`
- After 19 rolls `[7, 3]`: spare, return False. Good.
- After 20 rolls `[7, 3, 2]`: `tenth = [7, 3, 2]`, spare case, return True. Game over. Good.

So the fix is to correct `_is_game_over`. Let me update the code.

Actually, let me also double-check the `_validate` logic for the tenth frame with a spare fill ball. When rolling the 21st ball after a spare in the tenth frame: rolls so far `[...7, 3]`, `idx` points to tenth frame start. `tenth = rolls[idx:]` = `[7, 3]`, `len(tenth) == 2`. We go into the `len(tenth) == 2` branch. `tenth[0] != 10`, `tenth[1] != 10`, so we check `pins > 10 - tenth[1]` = `pins > 10 - 3` = `pins > 7`. For a roll of 7, that's fine. Good.

Let me make the fix.