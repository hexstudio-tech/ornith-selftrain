The tests failed:
```
1..12
not ok 1 counts and bytes per path, largest count first
# (from function `show' in file ./log-report.bats, line 11,
#  from function `out' in file ./log-report.bats, line 12,
#  in test file ./log-report.bats, line 20)
#   `out "3 17 /a" "2 6 /b" "1 0 /c"' failed
# status 0
# out: 17	/a
# 6	/b
# err: skipped 1 bad line
not ok 2 ties are sorted by path in byte order
# (from function `show' in file ./log-report.bats, line 11,
#  from function `out' in file ./log-report.bats, line 12,
#  in test file ./log-report.bats, line 27)
#   `out "2 2 /a" "1 1 /B" "1 1 /b"' failed
# status 0
# out: 2	/a
# 1	/B
# 1	/b
# err:
not ok 3 the query string is not part of the path
# (from function `show' in file ./log-report.bats, line 11,
#  from function `out' in file ./log-report.bats, line 12,
#  in test file ./log-report.bats, line 33)
#   `out "3 6 /s" "1 0 /"' failed
# status 0
# out: 6	/s
# 0	/
# err:
not ok 4 only the first N lines
# (from function `show' in file ./log-report.bats, line 11,
#  in test file ./log-report.bats, line 40)
#   `[ "${#lines[@]}" -eq 10 ] && [ "${lines[0]}" = "2 2 /z" ] && [ "${lines[9]}" = "1 1 /i" ] || show' failed
# status 0
# out: 2	/z
# 1	/a
# 1	/b
# 1	/c
# 1	/d
# 1	/e
# 1	/f
# 1	/g
# 1	/h
# 1	/i
# err:
not ok 5 bad lines are skipped and counted
# (from function `show' in file ./log-report.bats, line 11,
#  from function `out' in file ./log-report.bats, line 12,
#  in test file ./log-report.bats, line 50)
#   `out "1 1 /a" "1 0 /b"' failed
# status 0
# out: 1	/a
# 1	c
# err: skipped 5 bad lines
not ok 6 several spaces between fields
# (from function `show' in file ./log-report.bats, line 11,
#  from function `out' in file ./log-report.bats, line 12,
#  in test file ./log-report.bats, line 60)
#   `out "1 3 /a"' failed
# status 0
# out: 3	/a
# err:
ok 7 status classes
not ok 8 several files and standard input
# (from function `show' in file ./log-report.bats, line 11,
#  from function `out' in file ./log-report.bats, line 12,
#  in test file ./log-report.bats, line 73)
#   `out "1 1 /a" "1 2 /b"' failed
# status 0
# out: 1	/a
# 2	/b
# err:
not ok 9 strange paths are printed as they are
# (from function `show' in file ./log-report.bats, line 11,
#  from function `out' in file ./log-report.bats, line 12,
#  in test file ./log-report.bats, line 84)
#   `out "1 1 %s%d" "1 1 -n" "1 1 /*" '1 1 \n'' failed
# status 0
# out: 1	%s%d
# 1	-n
# 1	/*
# 1	\n
# err:
not ok 10 files whose names start with a dash
# (from function `show' in file ./log-report.bats, line 11,
#  from function `out' in file ./log-report.bats, line 12,
#  in test file ./log-report.bats, line 92)
#   `out "1 1 /x"' failed
# status 0
# out: 1	/x
# err:
ok 11 usage errors
not ok 12 unreadable files
# (from function `show' in file ./log-report.bats, line 11,
#  in test file ./log-report.bats, line 108)
#   `[ "$status" -eq 1 ] && [ -z "$output" ] && [ "$stderr" = "log-report.sh: cannot read missing" ] || show' failed
# status 1
# out:
# err: /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/bash-log-report/./log-report.sh: line 115: missing: No such file or directory
# log-report.sh: cannot read missing

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.