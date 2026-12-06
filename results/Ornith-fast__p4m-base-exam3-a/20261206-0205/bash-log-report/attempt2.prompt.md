The tests failed:
```
1..12
not ok 1 counts and bytes per path, largest count first
# (from function `show' in file ./log-report.bats, line 11,
#  from function `out' in file ./log-report.bats, line 12,
#  in test file ./log-report.bats, line 20)
#   `out "3 17 /a" "2 6 /b" "1 0 /c"' failed
# status 0
# out: 2 17 /a
# 1 5 /b
# 1  /c
# err: /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/bash-log-report/./log-report.sh: line 96: -: arithmetic syntax error: operand expected (error token is "-")
ok 2 ties are sorted by path in byte order
ok 3 the query string is not part of the path
ok 4 only the first N lines
not ok 5 bad lines are skipped and counted
# (from function `show' in file ./log-report.bats, line 11,
#  from function `out' in file ./log-report.bats, line 12,
#  in test file ./log-report.bats, line 50)
#   `out "1 1 /a" "1 0 /b"' failed
# status 0
# out: 1 1 /a
# 1  /b
# err: /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/bash-log-report/./log-report.sh: line 96: -: arithmetic syntax error: operand expected (error token is "-")
# skipped 5 bad lines
ok 6 several spaces between fields
ok 7 status classes
not ok 8 several files and standard input
# (from function `show' in file ./log-report.bats, line 11,
#  from function `out' in file ./log-report.bats, line 12,
#  in test file ./log-report.bats, line 75)
#   `out "1 1 /a" "1 2 /b" "1 4 /c"' failed
# status 2
# out:
# err: usage: log-report.sh [-n N] [-s] [--] [FILE...]
ok 9 strange paths are printed as they are
ok 10 files whose names start with a dash
ok 11 usage errors
ok 12 unreadable files

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.