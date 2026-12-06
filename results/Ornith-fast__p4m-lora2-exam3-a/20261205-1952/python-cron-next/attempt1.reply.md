Looking at this problem, I need to:
1. Parse 5 cron fields with support for lists, ranges, steps, and month/weekday names
2. Handle the day-matching logic (OR when both DOM and DOW restricted, else AND)
3. Find the next matching minute efficiently using chunk-skipping
4. Raise `CronError` for all the specified error conditions

Let me write the implementation:

```python
from datetime import datetime, timedelta


class CronError(Exception):
    pass


MONTHS = {
    'jan': 1, 'feb': 2, 'mar': 3, 'apr': 4, 'may': 5, 'jun': 6,
    'jul': 7, 'aug': 8, 'sep': 9, 'oct': 10, 'nov': 11, 'dec': 12,
}

DOW = {
    'sun': 0, 'mon': 1, 'tue': 2, 'wed': 3, 'thu': 4, 'fri': 5, 'sat': 6,
}


def _parse_value(s, min_val, max_val, aliases):
    s = s.strip()
    if aliases and s.lower() in aliases:
        v = aliases[s.lower()]
    elif s.isdigit():
        v = int(s)
    else:
        raise CronError(f"invalid value: {s!r}")
    if v < min_val or v > max_val:
        raise CronError(f"value out of range: {v}")
    return v


def _parse_field(field, min_val, max_val, aliases=None):
    values = set()
    for item in field.split(','):
        item = item.strip()
        if item == '':
            raise CronError("empty item")
        if '/' in item:
            parts = item.split('/')
            if len(parts) != 2:
                raise CronError("malformed item")
            base, step_str = parts
            if not step_str.isdigit():
                raise CronError(f"invalid step: {step_str!r}")
            step = int(step_str)
            if step == 0:
                raise CronError("step must be non-zero")
        else:
            base = item
            step = 1

        if base == '*':
            start, end = min_val, max_val
        elif '-' in base:
            rng = base.split('-')
            if len(rng) != 2:
                raise CronError("malformed range")
            a = _parse_value(rng[0], min_val, max_val, aliases)
            b = _parse_value(rng[1], min_val, max_val, aliases)
            if a > b:
                raise CronError("range goes down")
            start, end = a, b
        else:
            v = _parse_value(base, min_val, max_val, aliases)
            start = end = v

        for val in range(start, end + 1, step):
            values.add(val)
    return values


def _first_of_next_month(t):
    if t.month == 12:
        return datetime(t.year + 1, 1, 1, 0, 0)
    return datetime(t.year, t.month + 1, 1, 0, 0)


def _next_day(t):
    return datetime(t.year, t.month, t.day) + timedelta(days=1)


def _first_of_next_hour(t):
    return datetime(t.year, t.month, t.day, t.hour) + timedelta(hours=1)


def _add_years(d, years):
    try:
        return d.replace(year=d.year + years)
    except ValueError:
        return d.replace(year=d.year + years, day=28)


def next_run(expression, after):
    fields = expression.split()
    if len(fields) != 5:
        raise CronError("expected five fields")

    minute_vals = _parse_field(fields[0], 0, 59)
    hour_vals = _parse_field(fields[1], 0, 23)
    dom_vals = _parse_field(fields[2], 1, 31)
    dom_restricted = (fields[2] == '*')
    month_vals = _parse_field(fields[3], 1, 12, MONTHS)
    dow_vals = _parse_field(fields[4], 0, 7, DOW)
    dow_restricted = (fields[4] == '*')
    if 7 in dow_vals:
        dow_vals.discard(7)
        dow_vals.add(0)

    def day_ok(t):
        dom_ok = t.day in dom_vals
        cron_dow = (t.weekday() + 1) % 7
        dow_ok = cron_dow in dow_vals
        if dom_restricted and dow_restricted:
            return dom_ok or dow_ok
        return dom_ok and dow_ok

    start = after.replace(second=0, microsecond=0) + timedelta(minutes=1)
    limit = _add_years(after, 8)

    t = start
    while t <= limit:
        if t.month not in month_vals:
            t = _first_of_next_month(t)
            continue
        if not day_ok(t):
            t = _next_day(t)
            continue
        if t.hour not in hour_vals:
            t = _first_of_next_hour(t)
            continue
        if t.minute not in minute_vals:
            t = t + timedelta(minutes=1)
            continue
        return t

    raise CronError("no matching minute within 8 years")
```

**Key design decisions:**

- **Parsing**: Each field splits on `,`; each item handles optional `/step`, `*`, `a-b` ranges, or single values. Values are validated against field bounds, ranges must go up, steps must be positive. Month names (`jan`–`dec`) and weekday names (`sun`–`sat`) are resolved case-insensitively, even inside ranges.

- **Step semantics**: `range(start, end+1, step)` correctly yields `*/15`→`0,15,30,45`, `10-20/5`→`10,15,20`, and `7/10`→`7` (since `range(7,8,10)`=`[7]`).

- **Day matching**: `dom_restricted`/`dow_restricted` are true only when the field is exactly `*`. When both are restricted, days match on OR; otherwise AND. Weekday is converted from Python's Monday-based `weekday()` to cron's Sunday-based scheme via `(weekday+1)%7`, and `7` is normalized to `0`.

- **Search**: Instead of minute-by-minute (up to ~4M iterations), I skip whole months/days/hours when they can't match, keeping it fast even for sparse expressions like `0 0 29 2 *`. The search starts at `after` rounded up to the next minute (strictly after), bounded by `after + 8 years`.