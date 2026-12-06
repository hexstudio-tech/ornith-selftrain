# Task

# Cron: next run

Implement `next_run(expression, after)` in `cron_next.py`: the first minute strictly after the `datetime` `after` that
matches a cron expression. The result has seconds and microseconds set to 0. There are no time zones.

## Expression

Five fields separated by one or more spaces: minute (0-59), hour (0-23), day of the month (1-31), month (1-12), day of the
week (0-7, where both 0 and 7 are Sunday). Each field is a list of items separated by `,`; an item is:

- `*` (every value), a number, or a range `a-b` (with `a <= b`);
- any of those followed by `/n`, which keeps one value every `n` starting from the first one of the item (`*/15` in the
  minute field is 0, 15, 30, 45; `10-20/5` is 10, 15, 20; `7/10` is the same as `7`);
- months may also be written `jan` ... `dec` and days of the week `sun` ... `sat`, in any case, also inside ranges.

A day matches when the month matches and the days match. A day field is *restricted* unless it is exactly `*` (so
`*/2` is restricted). If both the day of the month and the day of the week are restricted, a day matches if **either** of
them matches; otherwise it must match both.

## Errors

`CronError` (an `Exception`) when the expression does not have five fields, an item is malformed, a value is out of range,
a range goes down, or a step is 0. Also when no matching minute exists in the 8 years after `after` (for example
`0 0 30 2 *`).


# Editable files

cron_next.py
```
class CronError(Exception):
    pass


def next_run(expression, after):
    pass
```


Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.