The tests failed:
```
...F....                                                                 [100%]
=================================== FAILURES ===================================
_________________________ test_months_and_days_by_name _________________________

    def test_months_and_days_by_name():
        assert next_run("0 12 * FEB-apr mon", T) == dt(2026, 3, 16, 12, 0)
        assert next_run("0 0 1 dec *", T) == dt(2026, 12, 1, 0, 0)
        assert next_run("0 0 * * Sun", T) == dt(2026, 3, 15, 0, 0)
>       assert next_run("0 0 * * 7", T) == dt(2026, 3, 15, 0, 0)
               ^^^^^^^^^^^^^^^^^^^^^^^^

cron_next_test.py:35: 
_ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ 

expression = '0 0 * * 7', after = datetime.datetime(2026, 3, 14, 15, 9, 26, 535)

    def next_run(expression, after):
        fields = expression.split()
        if len(fields) != 5:
            raise CronError("expected 5 fields, got %d" % len(fields))
    
        minute_field, hour_field, dom_field, month_field, dow_field = fields
    
        minutes = _parse_field(minute_field, 0, 59)
        hours = _parse_field(hour_field, 0, 23)
        dom_values = _parse_field(dom_field, 1, 31)
        months = _parse_field(month_field, 1, 12, MONTHS)
        dow_values = _parse_field(dow_field, 0, 7, DOW)
    
        dom_restricted = dom_field.strip() != '*'
        dow_restricted = dow_field.strip() != '*'
    
        sorted_hours = sorted(hours)
        sorted_minutes = sorted(minutes)
    
        deadline = _add_years(after, 8)
    
        # Start strictly after `after`, on a minute boundary.
        year = after.replace(second=0, microsecond=0).year
        month = after.replace(second=0, microsecond=0).month
    
        while True:
            if (year, month) > (deadline.year, deadline.month):
>               raise CronError("no matching time within 8 years")
E               cron_next.CronError: no matching time within 8 years

cron_next.py:128: CronError
=========================== short test summary info ============================
FAILED cron_next_test.py::test_months_and_days_by_name - cron_next.CronError:...
1 failed, 7 passed in 0.03s

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.