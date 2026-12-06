The tests failed:
```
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
    
>       return set(range(start, end + 1, step))
                                         ^^^^
E       UnboundLocalError: cannot access local variable 'step' where it is not associated with a value

cron_next.py:72: UnboundLocalError
__________________________________ test_never __________________________________

    def test_never():
        with pytest.raises(CronError):
>           next_run("0 0 30 2 *", T)

cron_next_test.py:66: 
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 
cron_next.py:122: in next_run
    dom_restricted, dow_restricted) = _parse(expression)
                                      ^^^^^^^^^^^^^^^^^^
cron_next.py:80: in _parse
    minute_set = _parse_item(fields[0], 0)
                 ^^^^^^^^^^^^^^^^^^^^^^^^^
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 

item = '0', idx = 0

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
    
>       return set(range(start, end + 1, step))
                                         ^^^^
E       UnboundLocalError: cannot access local variable 'step' where it is not associated with a value

cron_next.py:72: UnboundLocalError
=========================== short test summary info ============================
FAILED cron_next_test.py::test_every_minute_and_strictly_after - UnboundLocal...
FAILED cron_next_test.py::test_fixed_times - UnboundLocalError: cannot access...
FAILED cron_next_test.py::test_lists_ranges_and_steps - UnboundLocalError: ca...
FAILED cron_next_test.py::test_months_and_days_by_name - UnboundLocalError: c...
FAILED cron_next_test.py::test_day_of_month_or_day_of_week - UnboundLocalErro...
FAILED cron_next_test.py::test_short_months_and_leap_years - UnboundLocalErro...
FAILED cron_next_test.py::test_errors - UnboundLocalError: cannot access loca...
FAILED cron_next_test.py::test_never - UnboundLocalError: cannot access local...
8 failed in 0.05s

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.