Let me analyze this task carefully.

I need to implement `next_run(expression, after)` in `cron_next.py`.

Let me understand the requirements:

1. **Cron expression**: Five fields separated by one or more spaces:
   - minute (0-59)
   - hour (0-23)
   - day of the month (1-31)
   - month (1-12)
   - day of the week (0-7, where both 0 and 7 are Sunday)

2. **Each field** is a list of items separated by `,`; an item is:
   - `*` (every value), a number, or a range `a-b` (with `a <= b`)
   - any of those followed by `/n`, which keeps one value every `n` starting from the first one of the item
     - `*/15` in the minute field is 0, 15, 30, 45
     - `10-20/5` is 10, 15, 20
     - `7/10` is the same as `7`
   - months may be written `jan` ... `dec` and days of the week `sun` ... `sat`, in any case, also inside ranges.

3. **Day matching**: A day matches when the month matches and the days match. A day field is *restricted* unless it is exactly `*` (so `*/2` is restricted). If both the day of the month and the day of the week are restricted, a day matches if **either** of them matches; otherwise it must match both.

4. **Errors**: `CronError` (an `Exception`) when:
   - the expression does not have five fields
   - an item is malformed
   - a value is out of range
   - a range goes down
   - a step is 0
   - Also when no matching minute exists in the 8 years after `after` (for example `0 0 30 2 *`).

Let me think about the parsing logic.

For each field, I need to know the min and max values:
- minute: 0-59
- hour: 0-23
- day of month: 1-31
- month: 1-12
- day of week: 0-7 (0 and 7 are Sunday)

Let me define the field specs:
```python
FIELDS = [
    ('minute', 0, 59),
    ('hour', 0, 23),
    ('day', 1, 31),
    ('month', 1, 12),
    ('dow', 0, 7),
]
```

For month and dow, I need to handle names.

Let me write a function to parse a single value into a number:

```python
MONTHS = {
    'jan': 1, 'feb': 2, 'mar': 3, 'apr': 4, 'may': 5, 'jun': 6,
    'jul': 7, 'aug': 8, 'sep': 9, 'oct': 10, 'nov': 11, 'dec': 12
}

DOW = {
    'sun': 0, 'mon': 1, 'tue': 2, 'wed': 3, 'thu': 4, 'fri': 5, 'sat': 6
}
```

For a value, I need to handle:
- A name (month or dow)
- A number

Let me write `parse_value(s, field_index)`:

```python
def parse_value(s, field_index):
    s = s.strip().lower()
    if field_index == 3:  # month
        if s in MONTHS:
            return MONTHS[s]
    elif field_index == 4:  # dow
        if s in DOW:
            return DOW[s]
    if not s.isdigit():
        raise CronError(...)
    return int(s)
```

Wait, but for negative numbers? `-5`? The `isdigit()` would fail on that. Good.

Now for parsing an item:

```python
def parse_item(item, field_index):
    min_val, max_val = FIELDS[field_index][1], FIELDS[field_index][2]
    
    # Handle step
    if '/' in item:
        parts = item.split('/')
        if len(parts) != 2:
            raise CronError(...)
        base, step_str = parts
        if not step_str.isdigit() or int(step_str) == 0:
            raise CronError(...)
        step = int(step_str)
    else:
        base = item
        step = 1
    
    # Handle base
    if base == '*':
        start, end = min_val, max_val
    elif '-' in base:
        range_parts = base.split('-')
        if len(range_parts) != 2:
            raise CronError(...)
        start = parse_value(range_parts[0], field_index)
        end = parse_value(range_parts[1], field_index)
        if start > end:
            raise CronError(...)
    else:
        start = parse_value(base, field_index)
        end = start
    
    # Validate range
    if start < min_val or end > max_val:
        raise CronError(...)
    
    # Generate values
    values = list(range(start, end + 1, step))
    return set(values)
```

Wait, there's a subtlety with the step. `7/10` is the same as `7`. So when base is a single value `7`, start = end = 7, and range(7, 8, 10) = [7]. Good.

For `*/15` in minute: base = '*', step = 15, start = 0, end = 59, range(0, 60, 15) = [0, 15, 30, 45]. Good.

For `10-20/5`: start = 10, end = 20, step = 5, range(10, 21, 5) = [10, 15, 20]. Good.

Now I need to validate the step. The task says "a step is 0" is an error. What about negative step? `int(step_str)` — if step_str is like `-5`, then `isdigit()` fails. Good.

Hmm, but wait. Let me reconsider. For the step, should I check `isdigit`? What if step is empty like `*/`? Then step_str = '', `'' .isdigit()` is False, so error. Good.

Now, the "restricted" concept. A day field is restricted unless it is exactly `*`. So I need to track whether the original field string is exactly `*`.

Let me think. For day of month and day of week:
- If either is restricted (not exactly `*`), and both are restricted, then a day matches if EITHER matches.
- Otherwise (at least one is `*`), a day must match BOTH.

So I need to parse the day fields and track if they're exactly `*`.

Let me now think about the matching logic.

For a given datetime `dt`:
- month matches if `dt.month in month_set`
- day of month matches if `dt.day in dom_set`
- day of week matches if `dt.weekday()` maps correctly to dow_set

For day of week, Python's `dt.weekday()` returns 0 for Monday ... 6 for Sunday. But cron dow uses 0-7 where 0 and 7 are Sunday, 1 is Monday, ..., 6 is Saturday.

So I need to convert. Let me use `dt.isoweekday()` which returns 1 for Monday ... 7 for Sunday. That maps directly to cron dow where 1=Monday, ..., 6=Saturday, 7=Sunday. And 0=Sunday too.

So cron dow set contains values in 0-7. For matching, I compute `isoweekday()` (1-7), and check if it's in the set, OR if it's Sunday (isoweekday == 7) and 0 is in the set.

Actually, let me normalize. Let me convert the dow set to a canonical form. Since 0 and 7 both mean Sunday, I could normalize 7 to 0. But then matching: `isoweekday()` gives 7 for Sunday. Hmm.

Let me just handle it directly. For a given date:
```python
iso = dt.isoweekday()  # 1=Mon ... 7=Sun
dow_match = (iso in dow_set) or (iso == 7 and 0 in dow_set)
```

Wait, if dow_set contains 7, then iso==7 matches. If dow_set contains 0, then for Sunday (iso==7), 0 in dow_set matches. So this handles both. Good.

Actually let me double check: if dow_set = {0}, then Sunday matches (iso==7, 0 in set). Monday (iso==1) doesn't match. Good.
If dow_set = {7}, then Sunday matches (iso==7 in set). Good.
If dow_set = {0, 7}, same as {0}. Good.

Now the day matching:
```python
month_ok = dt.month in month_set
dom_ok = dt.day in dom_set
dow_ok = ...

if dom_restricted and dow_restricted:
    day_ok = dom_ok or dow_ok
else:
    day_ok = dom_ok and dow_ok

# Full match
if month_ok and day_ok and hour_ok and minute_ok:
    return dt
```

Wait, but the month is part of the day matching concept? Let me re-read.

"A day matches when the month matches and the days match."

Hmm, so "day" here includes month. Let me re-read the whole thing.

"A day matches when the month matches and the days match. A day field is *restricted* unless it is exactly `*`..."

I think "day" in this context refers to the date (day of month + day of week). And "the days match" refers to day of month and day of week.

So the full match is:
- minute matches
- hour matches
- month matches
- day (dom/dow logic) matches

Let me structure it as:
```python
def matches(dt):
    if dt.minute not in minute_set:
        return False
    if dt.hour not in hour_set:
        return False
    if dt.month not in month_set:
        return False
    # day logic
    dom_ok = dt.day in dom_set
    dow_ok = ...
    if dom_restricted and dow_restricted:
        day_ok = dom_ok or dow_ok
    else:
        day_ok = dom_ok and dow_ok
    return day_ok
```

Now the search. I need to find the first minute strictly after `after`. So I start from `after` and increment by 1 minute, checking each minute.

But this could be slow if the next match is far away. The task says "no matching minute exists in the 8 years after `after`". So I should search up to 8 years.

Let me think about efficiency. Incrementing minute by minute for 8 years is 8 * 365 * 24 * 60 = ~4.2 million iterations. That might be acceptable but slow. Let me do a smarter approach.

Actually, let me do a field-by-field approach:
1. Start with `after + 1 minute` (since strictly after, and we want the first minute after).

Wait, "the first minute strictly after the datetime after". So if `after` is 12:00:00 and the cron is `* * * * *`, then the next run is 12:01:00 (strictly after). But if `after` is 12:00:30, then... hmm. The result has seconds and microseconds set to 0. So we're looking at minute granularity.

"the first minute strictly after the datetime after that matches". So we need the first minute M such that M > after (as a point in time) and M matches. Since M has seconds=0, microseconds=0, and after might have seconds. If after is 12:00:30, then minute 12:00:00 is not strictly after (it's before). Minute 12:01:00 is strictly after. So we start checking from the next minute after `after`'s minute if after has non-zero seconds, else from the next minute.

Hmm, let me think. "strictly after" means M > after. 

If after = 12:00:30, then:
- 12:00:00 < after, not valid
- 12:01:00 > after, valid (if matches)

If after = 12:00:00, then:
- 12:00:00 == after, not strictly after
- 12:01:00 > after, valid

So in both cases, we start from 12:01:00. 

Let me compute the starting point:
```python
# Truncate after to minute
candidate = after.replace(second=0, microsecond=0)
if candidate <= after:
    candidate += timedelta(minutes=1)
```

Wait: if after = 12:00:30, candidate = 12:00:00, which is <= after (12:00:00 <= 12:00:30), so candidate = 12:01:00. Good.
If after = 12:00:00, candidate = 12:00:00, which is <= after (equal), so candidate = 12:01:00. Good.
If after = 12:00:00.000001, candidate = 12:00:00 <= after, candidate = 12:01:00. Good.

So candidate is the first minute strictly after `after`.

Now I search from candidate forward. Let me do the field-by-field approach for efficiency.

Approach:
```python
def next_run(expression, after):
    # parse
    ...
    candidate = after.replace(second=0, microsecond=0)
    if candidate <= after:
        candidate += timedelta(minutes=1)
    
    limit = after + timedelta(years=8)  # hmm, timedelta doesn't have years
    
    # search
    while candidate <= limit:
        if matches(candidate):
            return candidate
        # advance
        ...
    raise CronError(...)
```

For advancing efficiently:
- If minute doesn't match, advance to next minute. But better: find the next minute in minute_set that is > current minute. If none, reset minute to smallest in set, increment hour.
- Similarly for hour, month, etc.

Let me implement a smart advance:

```python
while candidate <= limit:
    if candidate.month not in month_set:
        # advance to first day of next valid month
        ...
    ...
```

Actually, let me think of a cleaner approach. Let me iterate minute by minute but skip efficiently.

Let me do this:

```python
def next_run(expression, after):
    minute_set, hour_set, dom_set, month_set, dow_set, dom_restricted, dow_restricted = parse(expression)
    
    candidate = after.replace(second=0, microsecond=0)
    if candidate <= after:
        candidate += timedelta(minutes=1)
    
    limit = after + timedelta(days=366*8)  # approximate 8 years
    
    while candidate <= limit:
        if candidate.month not in month_set:
            # jump to first minute of next month
            candidate = advance_month(candidate)
            continue
        if not (candidate.day in dom_set or dow_match(candidate, dow_set) with logic):
            candidate = advance_day(candidate)
            continue
        if candidate.hour not in hour_set:
            candidate = advance_hour(candidate)
            continue
        if candidate.minute not in minute_set:
            candidate = advance_minute(candidate)
            continue
        return candidate
    
    raise CronError("no matching time found")
```

Hmm, this is getting complex. Let me think about the advance functions.

Actually, let me simplify. Since 8 years is at most ~4.2 million minutes, and Python can do simple loops fast, but 4.2M iterations with function calls might take a few seconds. Let me do the smarter approach to be safe.

Let me implement the field-by-field advance carefully.

Actually, let me reconsider. The cleanest robust approach: iterate minute by minute but with smart jumps. Let me write helper functions.

Let me define the matching function first, then the advance logic.

```python
import datetime

MONTHS = {...}
DOW = {...}

FIELDS = [
    (0, 59),   # minute
    (0, 23),   # hour
    (1, 31),   # day of month
    (1, 12),   # month
    (0, 7),    # day of week
]
```

Parse:
```python
def _parse_value(s, idx):
    s = s.strip().lower()
    if idx == 3 and s in MONTHS:
        return MONTHS[s]
    if idx == 4 and s in DOW:
        return DOW[s]
    if not s.isdigit():
        raise CronError(f"invalid value: {s}")
    return int(s)
```

Wait, I need to be careful. `s.isdigit()` returns False for empty string and negative numbers. Good. But what about something like `5a`? `isdigit()` returns False. Good.

```python
def _parse_item(item, idx):
    lo, hi = FIELDS[idx]
    
    step = 1
    if '/' in item:
        parts = item.split('/')
        if len(parts) != 2 or parts[0] == '' or parts[1] == '':
            raise CronError(...)
        base, step_s = parts
        if not step_s.isdigit():
            raise CronError(...)
        step = int(step_s)
        if step == 0:
            raise CronError(...)
    else:
        base = item
    
    if base == '*':
        start, end = lo, hi
    elif '-' in base:
        rp = base.split('-')
        if len(rp) != 2:
            raise CronError(...)
        start = _parse_value(rp[0], idx)
        end = _parse_value(rp[1], idx)
        if start > end:
            raise CronError(...)
    else:
        start = _parse_value(base, idx)
        end = start
    
    if start < lo or end > hi:
        raise CronError(...)
    
    return set(range(start, end + 1, step))
```

Wait, there's an issue with the step and single value. `7/10` → base='7', step=10, start=end=7, range(7, 8, 10) = {7}. Good.

But what about `*/15`? base='*', step=15, start=0, end=59, range(0, 60, 15) = {0,15,30,45}. Good.

Now, one concern: the range validation. For dow, hi=7. So `0-7` is valid. `5-7` valid. But what about a name like `mon-fri`? start=1, end=5. Good.

Hmm wait, but there's a subtlety. For dow, should I normalize 7 to 0? Let me keep the set as-is (0-7) and handle matching specially.

Actually, let me reconsider. If someone writes `7`, the set is {7}. If someone writes `0`, the set is {0}. Both mean Sunday. For matching, I'll handle it.

Let me now think about whether there could be an issue with the step for ranges that don't divide evenly. E.g., `10-20/5` = {10,15,20}. `10-20/7` = range(10, 21, 7) = {10, 17}. That's fine, just keeps every 7th starting from 10.

Now the main search. Let me write the matching:

```python
def _matches(dt, minute_set, hour_set, dom_set, month_set, dow_set, dom_restricted, dow_restricted):
    if dt.minute not in minute_set:
        return False
    if dt.hour not in hour_set:
        return False
    if dt.month not in month_set:
        return False
    dom_ok = dt.day in dom_set
    iso = dt.isoweekday()  # 1=Mon..7=Sun
    dow_ok = (iso in dow_set) or (iso == 7 and 0 in dow_set)
    if dom_restricted and dow_restricted:
        return dom_ok or dow_ok
    else:
        return dom_ok and dow_ok
```

Now the search with smart jumps. Let me implement:

```python
def next_run(expression, after):
    ...parse...
    
    candidate = after.replace(second=0, microsecond=0)
    if candidate <= after:
        candidate = candidate + timedelta(minutes=1)
    
    limit = after + timedelta(days=2923)  # 8 years * 365.25 ≈ 2922
    
    while candidate <= limit:
        if candidate.month not in month_set:
            # jump to first minute of next valid month
            y, m = candidate.year, candidate.month
            # find next month in month_set after m
            nm = None
            for mm in range(m+1, 13):
                if mm in month_set:
                    nm = mm
                    break
            if nm is None:
                y += 1
                for mm in range(1, 13):
                    if mm in month_set:
                        nm = mm
                        break
                else:
                    # no month matches (shouldn't happen if month_set non-empty)
                    raise CronError(...)
            candidate = datetime.datetime(y, nm, 1, 0, 0)
            continue
        
        if not _day_matches(candidate, ...):
            candidate = candidate + timedelta(days=1)
            candidate = candidate.replace(hour=0, minute=0)
            continue
        
        if candidate.hour not in hour_set:
            # advance to next hour
            adv = candidate + timedelta(hours=1)
            candidate = adv.replace(minute=0)
            continue
        
        if candidate.minute not in minute_set:
            adv = candidate + timedelta(minutes=1)
            candidate = adv
            continue
        
        return candidate
    
    raise CronError("no matching time in 8 years")
```

Hmm wait, there's a bug in the day advance. If I do `candidate + timedelta(days=1)` then `replace(hour=0, minute=0)`, that resets to midnight of next day. But the `_day_matches` check should be done at a specific time. Let me reconsider.

Actually, the issue is that when checking day match, I want to check if the day (date) matches, regardless of time. So I can check at any time on that day. Let me restructure.

Let me think again. The candidate is a specific minute. I want to find the earliest minute >= candidate that matches.

Let me restructure the loop:

```python
while candidate <= limit:
    if candidate.month not in month_set:
        # jump forward to next valid month
        candidate = _next_valid_month(candidate)
        continue
    if not day_matches(candidate.date(), ...):
        # jump to next day at 00:00
        candidate = (candidate + timedelta(days=1)).replace(hour=0, minute=0)
        continue
    if candidate.hour not in hour_set:
        candidate = (candidate + timedelta(hours=1)).replace(minute=0)
        continue
    if candidate.minute not in minute_set:
        candidate = candidate + timedelta(minutes=1)
        continue
    return candidate
```

Wait, but there's a subtle issue. When I jump to next valid month, I set it to the 1st at 00:00. Then I check day match. If the day matches, I check hour. Good.

But when I jump to next day, I set to 00:00 of next day. Then check month (should still match since I only advanced a day), then day match, etc. Good.

Hmm, but actually there's a subtle issue with the month jump. If I jump to next valid month's 1st, but the day doesn't match on the 1st, I advance day by day. That's fine.

Let me reconsider the day advance. When day doesn't match, I advance to next day at 00:00. But wait, I should make sure I don't skip the current day incorrectly. Since day doesn't match for the whole day, advancing to next day is correct.

Actually, let me reconsider whether checking day at the current candidate time is fine. Since day matching only depends on the date (day of month, day of week, month), checking at candidate's date is fine. If it doesn't match, no time on this day will match, so advance to next day.

But there's an efficiency concern: if month matches but day doesn't match for many days, I advance day by day. That's at most 31 iterations per month. Fine.

Let me reconsider the month jump. `_next_valid_month`:

```python
def _next_valid_month(dt):
    for m in range(dt.month + 1, 13):
        if m in month_set:
            return datetime.datetime(dt.year, m, 1, 0, 0)
    for m in range(1, 13):
        if m in month_set:
            return datetime.datetime(dt.year + 1, m, 1, 0, 0)
    raise CronError("no month matches")
```

This is fine.

Now, the limit. 8 years. Let me compute. `after + timedelta(days=2922)`. 8 * 365 = 2920, plus 2 leap days ≈ 2922-2923. Let me use 2923 to be safe. Actually, the task says "in the 8 years after after". Let me use `after + timedelta(years=8)` — but timedelta doesn't support years. Let me use days.

Actually, let me think about what "8 years after after" means precisely. If after is 2000-01-01 00:00:00, then 8 years after is 2008-01-01 00:00:00. Let me compute this properly using date arithmetic.

Hmm, but leap years make this tricky. Let me just use a generous limit. The example `0 0 30 2 *` (Feb 30) never matches, so it should raise. Feb 30 doesn't exist. So no match ever. With an 8-year window, it won't match.

Let me use `limit = after + timedelta(days=366*8)` = after + 2928 days. That's a bit more than 8 years, should be safe. Actually, let me be careful not to make it too large (performance) or too small (might miss valid matches).

The maximum gap between matches for a valid cron expression... The rareest is something like "Feb 30" which never happens. But for things that do happen, like "last day of February", the max gap is... well, every year. For "30 Feb", never. For expressions that match at least once in 8 years, the gap is at most 8 years. So a window of 8 years should suffice. Let me use 366*8 days to be safe (covers leap years).

Actually, let me reconsider. The task explicitly says "in the 8 years after after". So the window is [after, after + 8 years). Let me compute after + 8 years as a date.

Let me compute the year+8:
```python
def _add_years(dt, years):
    year = dt.year + years
    # handle Feb 29
    ...
```

This is getting complicated. Let me just use days. 8 years = at most 8*366 = 2928 days (if all were leap, which they're not, but safe). Actually 8 consecutive years have at most 2 leap days, so 8*365 + 2 = 2922 days. Let me use 2923 days to be safe. Or just 2928.

Hmm, let me think about whether using too many days could cause a false negative. No — if there's a match within 8 years, it'll be found. Using more days just means we search a bit longer, which is fine (still bounded). But we must ensure that truly-impossible expressions (like Feb 30) don't match within our window. Feb 30 never matches regardless of window size. So using 2928 days is fine.

Wait, but there's a subtle issue. What if the expression is something that matches very rarely but within 8 years? Like "0 0 29 2 *" (Feb 29, leap year). That matches every 4 years. If after is 2001-03-01, the next is 2004-02-29, which is within 8 years. Good. My window of 2928 days from 2001-03-01 is 2009-02-xx, which includes 2004-02-29. Good.

What about "0 0 30 2 *" — never matches. Good, raises error.

Let me use `limit = after + timedelta(days=2923)`. Actually, let me reconsider — to be safe and match "8 years", let me compute exactly.

Actually, I'll compute the limit as `after`'s date + 8 years, then + some buffer. Let me just do:

```python
limit_year = after.year + 8
limit = datetime.datetime(limit_year, after.month, after.day, after.hour, after.minute, after.second)
# handle Feb 29
if limit < after:
    limit += timedelta(days=1)  # rough
```

Hmm, this is getting complicated. Let me just use a large enough day count. 8 years is at most 2922 days. Let me use 2923 days. Actually to be extra safe, let me use 3000 days. That's ~8.2 years. The performance cost is negligible since we jump efficiently.

Wait, but if I use 3000 days and the expression is Feb 30, we search 3000 days but never match, then raise. That's fine.

Actually, let me reconsider the performance. With smart jumps, even 3000 days is fast. The day-by-day loop runs at most ~31 times per month, and month jumps skip non-matching months. So it's very fast.

Let me finalize with `limit = after + timedelta(days=2923)`. Hmm, but let me reconsider the exact semantics. "no matching minute exists in the 8 years after after". So the window is (after, after + 8 years]. Or [after, after+8years]? Since we want strictly after, it's (after, after+8years]. Let me use limit = after + 8 years and check candidate <= limit.

Let me just compute 8 years properly:

```python
def _add_years(dt, n):
    year = dt.year + n
    month = dt.month
    day = dt.day
    # Validate day
    import calendar
    max_day = calendar.monthrange(year, month)[1]
    if day > max_day:
        day = max_day
    return datetime.datetime(year, month, day, dt.hour, dt.minute, dt.second, dt.microsecond)
```

Then `limit = _add_years(after, 8)`.

Hmm, but this could be slightly off. Let me think. If after is 2000-06-15 12:00:00, limit is 2008-06-15 12:00:00. The window is (2000-06-15 12:00:00, 2008-06-15 12:00:00]. That's 8 years. Good.

Actually, I realize I should double-check: does the problem want exactly 8 years, or is it just a heuristic to bound the search? The example `0 0 30 2 *` should raise because it never matches. Any reasonable bound works for that. Let me use the 8-year window computed properly.

Let me now also reconsider: the problem says "Also when no matching minute exists in the 8 years after after". So the bound is 8 years. Let me implement it as after + 8 years.

Let me now write the complete code.

```python
import datetime
import calendar


class CronError(Exception):
    pass


MONTHS = {
    'jan': 1, 'feb': 2, 'mar': 3, 'apr': 4, 'may': 5, 'jun': 6,
    'jul': 7, 'aug': 8, 'sep': 9, 'oct': 10, 'nov': 11, 'dec': 12,
}

DOW = {
    'sun': 0, 'mon': 1, 'tue': 2, 'wed': 3, 'thu': 4, 'fri': 5, 'sat': 6,
}

# (min, max) for each field
RANGES = [
    (0, 59),   # minute
    (0, 23),   # hour
    (1, 31),   # day of month
    (1, 12),   # month
    (0, 7),    # day of week
]


def _parse_value(s, idx):
    s = s.strip().lower()
    if idx == 3 and s in MONTHS:
        return MONTHS[s]
    if idx == 4 and s in DOW:
        return DOW[s]
    if not s.isdigit():
        raise CronError("invalid value: %r" % s)
    return int(s)


def _parse_item(item, idx):
    lo, hi = RANGES[idx]
    
    if '/' in item:
        parts = item.split('/')
        if len(parts) != 2:
            raise CronError("malformed item: %r" % item)
        base, step_s = parts
        if not step_s.isdigit():
            raise CronError("invalid step: %r" % item)
        step = int(step_s)
        if step == 0:
            raise CronError("step must be nonzero: %r" % item)
    else:
        base = item
    
    if base == '*':
        start, end = lo, hi
    elif '-' in base:
        rp = base.split('-')
        if len(rp) != 2:
            raise CronError("malformed range: %r" % base)
        start = _parse_value(rp[0], idx)
        end = _parse_value(rp[1], idx)
        if start > end:
            raise CronError("range goes down: %r" % base)
    else:
        start = _parse_value(base, idx)
        end = start
    
    if start < lo or end > hi:
        raise CronError("value out of range: %r" % base)
    
    return set(range(start, end + 1, step))


def _parse(expression):
    fields = expression.split()
    if len(fields) != 5:
        raise CronError("expected 5 fields, got %d" % len(fields))
    
    minute_set = _parse_item(fields[0], 0)
    hour_set = _parse_item(fields[1], 1)
    dom_set = _parse_item(fields[2], 2)
    month_set = _parse_item(fields[3], 3)
    dow_set = _parse_item(fields[4], 4)
    
    dom_restricted = fields[2].strip() != '*'
    dow_restricted = fields[4].strip() != '*'
    
    return minute_set, hour_set, dom_set, month_set, dow_set, dom_restricted, dow_restricted


def _day_matches(dt, dom_set, month_set, dow_set, dom_restricted, dow_restricted):
    if dt.month not in month_set:
        return False
    dom_ok = dt.day in dom_set
    iso = dt.isoweekday()  # 1=Mon .. 7=Sun
    dow_ok = (iso in dow_set) or (iso == 7 and 0 in dow_set)
    if dom_restricted and dow_restricted:
        return dom_ok or dow_ok
    return dom_ok and dow_ok


def _next_valid_month(dt, month_set):
    for m in range(dt.month + 1, 13):
        if m in month_set:
            return datetime.datetime(dt.year, m, 1, 0, 0)
    for m in range(1, 13):
        if m in month_set:
            return datetime.datetime(dt.year + 1, m, 1, 0, 0)
    raise CronError("no month matches")


def next_run(expression, after):
    minute_set, hour_set, dom_set, month_set, dow_set, dom_restricted, dow_restricted = _parse(expression)
    
    candidate = after.replace(second=0, microsecond=0)
    if candidate <= after:
        candidate = candidate + timedelta(minutes=1)
    
    limit = _add_years(after, 8)
    
    while candidate <= limit:
        if candidate.month not in month_set:
            candidate = _next_valid_month(candidate, month_set)
            continue
        if not _day_matches(candidate, dom_set, month_set, dow_set, dom_restricted, dow_restricted):
            candidate = (candidate + datetime.timedelta(days=1)).replace(hour=0, minute=0)
            continue
        if candidate.hour not in hour_set:
            candidate = (candidate + datetime.timedelta(hours=1)).replace(minute=0)
            continue
        if candidate.minute not in minute_set:
            candidate = candidate + datetime.timedelta(minutes=1)
            continue
        return candidate
    
    raise CronError("no matching time within 8 years")
```

Wait, I need to import timedelta. Let me use `datetime.timedelta`. And `_add_years`.

Let me reconsider the `candidate <= after` logic. `after` is a datetime. `candidate` is `after` truncated to minute. If `after` has seconds/microseconds, then candidate < after, so we advance by 1 minute. If `after` is exactly on a minute, candidate == after, and since we want strictly after, we advance by 1 minute. Good.

But wait, what if `after` is like 12:00:00.000000 exactly? Then candidate = 12:00:00, candidate <= after is True (equal), so candidate = 12:01:00.

Time is up. Stop thinking and write the final answer now.