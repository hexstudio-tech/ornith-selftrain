The failure is with the expression `0 0 * * 7`. Here `dow_field = "7"`, so `dow_restricted = True` (since it's not `*`). And `dom_field = "*"`, so `dom_restricted = False`.

Wait, but the issue is that `7` is a valid day of week (Sunday). Let me check my `_parse_field` for dow. The dow values are 0-7, and `7` maps to... wait, I pass `DOW` names but `7` isn't in DOW. Let me check.

Actually `_parse_value('7', 0, 7, DOW)` — DOW doesn't contain '7', but `'7'.isdigit()` is True, so `val = 7`. That's fine. So `dow_values = {7}`.

Now `dow_restricted = dow_field.strip() != '*'` → `"7" != "*" ` → True.
`dom_restricted = dom_field.strip() != '*'` → `"*" != "*"` → False.

So `dom_restricted=False, dow_restricted=True`. Then in `_day_matches`:
```python
if dom_restricted and dow_restricted:
    return dom_match or dow_match
return dom_match and dow_match
```
Since `dom_restricted` is False, we go to `return dom_match and dow_match`.

`dom_match = day in dom_values` where `dom_values = {1..31}` (from `*`), so always True.
`dow_match = cron_dow in dow_values` where `dow_values = {7}`.

For 2026-03-15 (Sunday), cron_dow = 0. `0 in {7}` → False!

That's the bug. The day of week 7 represents Sunday, but `cron_dow` computed via `(weekday() + 1) % 7` gives 0 for Sunday. So Sunday is represented as 0, not 7.

I need to normalize. When checking `dow_match`, I should treat both 0 and 7 as Sunday. So I should convert `dow_values` to a canonical form where Sunday is 0. If 7 is present, convert it to 0.

Let me fix: after parsing dow_values, replace 7 with 0.

Actually, the cleanest is to normalize the dow_values set: if 7 in dow_values, add 0 and remove 7. Or just check `cron_dow in dow_values or (cron_dow == 0 and 7 in dow_values)`.

Let me normalize the set: 
```python
if 7 in dow_values:
    dow_values.discard(7)
    dow_values.add(0)
```

This way, `dow_values = {0}` and `dow_match = (0 in {0})` → True for Sunday.

Let me apply this fix. I'll do it right after parsing dow_values.

Let me update the code.