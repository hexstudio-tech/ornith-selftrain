import re
from datetime import datetime, timedelta


class CronError(Exception):
    pass


MONTHS = "jan feb mar apr may jun jul aug sep oct nov dec".split()
DAYS = "sun mon tue wed thu fri sat".split()
FIELDS = [(0, 59, None), (0, 23, None), (1, 31, None), (1, 12, MONTHS), (0, 7, DAYS)]


def value(text, lo, names):
    t = text.lower()
    if names and t in names:
        return names.index(t) + (1 if names is MONTHS else 0)
    if not re.fullmatch(r"\d+", text):
        raise CronError(f"bad value: {text}")
    return int(text)


def field(text, lo, hi, names):
    out = set()
    for item in text.split(","):
        base, _, step = item.partition("/")
        if _ and not re.fullmatch(r"\d+", step):
            raise CronError(f"bad step: {item}")
        step = int(step) if _ else 1
        if step == 0:
            raise CronError("step 0")
        if base == "*":
            a, b = lo, hi
        elif "-" in base:
            a, b = (value(x, lo, names) for x in base.split("-", 1))
        else:
            a = value(base, lo, names)
            b = a
        if not (lo <= a <= hi and lo <= b <= hi) or a > b:
            raise CronError(f"out of range: {item}")
        out.update(range(a, b + 1, step))
    return out


def next_run(expression, after):
    parts = expression.split()
    if len(parts) != 5:
        raise CronError("five fields are needed")
    minutes, hours, dom, months, dow = (field(p, *spec) for p, spec in zip(parts, FIELDS))
    if 7 in dow:
        dow.add(0)
    both = parts[2] != "*" and parts[4] != "*"

    def day_ok(d):
        a, b = d.day in dom, (d.weekday() + 1) % 7 in dow
        return d.month in months and ((a or b) if both else (a and b))

    t = after.replace(second=0, microsecond=0) + timedelta(minutes=1)
    end = after + timedelta(days=8 * 366)
    while t <= end:
        if not day_ok(t):
            t = t.replace(hour=0, minute=0) + timedelta(days=1)
        elif t.hour not in hours:
            t = t.replace(minute=0) + timedelta(hours=1)
        elif t.minute not in minutes:
            t += timedelta(minutes=1)
        else:
            return t
    raise CronError("never runs")
