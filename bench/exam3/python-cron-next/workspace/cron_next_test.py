from datetime import datetime as dt

import pytest

from cron_next import CronError, next_run

T = dt(2026, 3, 14, 15, 9, 26, 535)  # a Saturday


def test_every_minute_and_strictly_after():
    assert next_run("* * * * *", T) == dt(2026, 3, 14, 15, 10)
    assert next_run("* * * * *", dt(2026, 3, 14, 15, 10)) == dt(2026, 3, 14, 15, 11)
    assert next_run("10 * * * *", dt(2026, 3, 14, 15, 10)) == dt(2026, 3, 14, 16, 10)


def test_fixed_times():
    assert next_run("30 9 * * *", T) == dt(2026, 3, 15, 9, 30)
    assert next_run("0 0 1 1 *", T) == dt(2027, 1, 1, 0, 0)
    assert next_run("59 23 31 12 *", dt(2026, 12, 31, 23, 59)) == dt(2027, 12, 31, 23, 59)


def test_lists_ranges_and_steps():
    assert next_run("*/15 * * * *", T) == dt(2026, 3, 14, 15, 15)
    assert next_run("10-20/5 * * * *", dt(2026, 3, 14, 15, 16)) == dt(2026, 3, 14, 15, 20)
    assert next_run("7/10 * * * *", dt(2026, 3, 14, 15, 8)) == dt(2026, 3, 14, 16, 7)
    assert next_run("0 8-10,14 * * *", T) == dt(2026, 3, 15, 8, 0)
    assert next_run("5,1,3 * * * *", dt(2026, 3, 14, 15, 1)) == dt(2026, 3, 14, 15, 3)
    assert next_run("0 */7 * * *", dt(2026, 3, 14, 21, 0)) == dt(2026, 3, 15, 0, 0)


def test_months_and_days_by_name():
    assert next_run("0 12 * FEB-apr mon", T) == dt(2026, 3, 16, 12, 0)
    assert next_run("0 0 1 dec *", T) == dt(2026, 12, 1, 0, 0)
    assert next_run("0 0 * * Sun", T) == dt(2026, 3, 15, 0, 0)
    assert next_run("0 0 * * 7", T) == dt(2026, 3, 15, 0, 0)
    assert next_run("0 0 * * 0", T) == dt(2026, 3, 15, 0, 0)
    assert next_run("0 0 * * 5-7", T) == dt(2026, 3, 15, 0, 0)


def test_day_of_month_or_day_of_week():
    # both restricted: the 20th or any Monday
    assert next_run("0 0 20 * mon", T) == dt(2026, 3, 16, 0, 0)
    assert next_run("0 0 20 * mon", dt(2026, 3, 16, 1, 0)) == dt(2026, 3, 20, 0, 0)
    # only the day of the month restricted
    assert next_run("0 0 20 * *", T) == dt(2026, 3, 20, 0, 0)
    # a step makes the field restricted
    assert next_run("0 0 */10 * mon", T) == dt(2026, 3, 16, 0, 0)
    assert next_run("0 0 1 * */7", T) == dt(2026, 3, 15, 0, 0)


def test_short_months_and_leap_years():
    assert next_run("0 0 31 * *", dt(2026, 4, 1)) == dt(2026, 5, 31, 0, 0)
    assert next_run("0 0 29 2 *", T) == dt(2028, 2, 29, 0, 0)


def test_errors():
    for bad in ["* * * *", "* * * * * *", "60 * * * *", "* 24 * * *", "* * 0 * *", "* * * 13 *", "* * * * 8",
                "5-1 * * * *", "*/0 * * * *", "a * * * *", "* * * foo *", "1,,2 * * * *", "-1 * * * *",
                "*/x * * * *", "1-2-3 * * * *", "", "* * * * mon-sat/0"]:
        with pytest.raises(CronError):
            next_run(bad, T)


def test_never():
    with pytest.raises(CronError):
        next_run("0 0 30 2 *", T)
    with pytest.raises(CronError):
        next_run("0 0 31 4,6 *", T)
