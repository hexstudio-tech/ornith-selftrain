Looking at this task, I need to:
1. Parse the 5 cron fields with support for `*`, ranges, steps, and month/weekday names
2. Handle the day-matching logic (restricted fields with OR semantics)
3. Search efficiently for the next matching minute within 8 years
4. Raise `CronError` for all malformed cases

Let me implement and verify against the examples.

```
cron_next.py
```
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


def _add_years(dt, n):
    year = dt.year + n
    max_day = calendar.monthrange(year, dt.month)[1]
    day = min(dt.day, max_day)
    return datetime.datetime(year, dt.month, day, dt.hour, dt.minute, dt.second, dt.microsecond)


def next_run(expression, after):
    (minute_set, hour_set, dom_set, month_set, dow_set,
     dom_restricted, dow_restricted) = _parse(expression)

    candidate = after.replace(second=0, microsecond=0)
    if candidate <= after:
        candidate = candidate + datetime.timedelta(minutes=1)

    limit = _add_years(after, 8)

    while candidate <= limit:
        if candidate.month not in month_set:
            candidate = _next_valid_month(candidate, month_set)
            continue
        if not _day_matches(candidate, dom_set, month_set, dow_set,
                            dom_restricted, dow_restricted):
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