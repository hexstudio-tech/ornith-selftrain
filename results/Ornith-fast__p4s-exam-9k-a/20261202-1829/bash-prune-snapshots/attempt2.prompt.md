The tests failed:
```
1..12
not ok 1 daily keeps the newest N and deletes the rest
# (from function `out' in file ./prune.bats, line 11,
#  in test file ./prune.bats, line 22)
#   `out "delete db_2026-01-01.tar.gz" "keep db_2026-01-02.tar.gz" "keep db_2026-01-05.tar.gz" "kept 2, deleted 1"' failed
# status 0
# delete db_2026-01-01.tar.gz
# delete db_2026-01-02.tar.gz
# delete db_2026-01-05.tar.gz
# kept 0, deleted 3
#
not ok 2 weekly uses ISO weeks, also across the year boundary
# (from function `out' in file ./prune.bats, line 11,
#  in test file ./prune.bats, line 32)
#   `out "delete db_2025-12-28.tar.gz" "delete db_2025-12-29.tar.gz" "delete db_2026-01-01.tar.gz" \' failed
# status 0
# delete db_2025-12-28.tar.gz
# delete db_2025-12-29.tar.gz
# delete db_2026-01-01.tar.gz
# delete db_2026-01-04.tar.gz
# delete db_2026-01-05.tar.gz
# kept 0, deleted 5
#
not ok 3 monthly skips empty months without counting them
# (from function `out' in file ./prune.bats, line 11,
#  in test file ./prune.bats, line 39)
#   `out "delete db_2025-03-10.tar.gz" "keep db_2025-03-20.tar.gz" "keep db_2025-07-01.tar.gz" \' failed
# status 0
# delete db_2025-03-10.tar.gz
# delete db_2025-03-20.tar.gz
# delete db_2025-07-01.tar.gz
# delete db_2026-01-31.tar.gz
# kept 0, deleted 4
#
not ok 4 rules are combined as a union
# (from function `out' in file ./prune.bats, line 11,
#  in test file ./prune.bats, line 46)
#   `out "delete db_2026-01-15.tar.gz" "keep db_2026-01-31.tar.gz" "delete db_2026-02-10.tar.gz" \' failed
# status 0
# delete db_2026-01-15.tar.gz
# delete db_2026-01-31.tar.gz
# delete db_2026-02-10.tar.gz
# delete db_2026-02-11.tar.gz
# delete db_2026-02-12.tar.gz
# kept 0, deleted 5
#
not ok 5 each name is its own group, even when one is a prefix of another
# (from function `out' in file ./prune.bats, line 11,
#  in test file ./prune.bats, line 53)
#   `out "delete db_2026-01-01.tar.gz" "keep db_2026-01-02.tar.gz" "delete db_eu_2026-01-01.tar.gz" \' failed
# status 0
# delete db_2026-01-01.tar.gz
# delete db_2026-01-02.tar.gz
# delete db_eu_2026-01-01.tar.gz
# delete db_eu_2026-01-02.tar.gz
# kept 0, deleted 4
#
not ok 6 names with spaces, glob characters, leading dash and dot
# (from function `out' in file ./prune.bats, line 11,
#  in test file ./prune.bats, line 61)
#   `out "delete *_2026-01-01.tar.gz" "keep *_2026-01-02.tar.gz" "delete -rf_2026-01-01.tar.gz" "keep -rf_2026-01-02.tar.gz" \' failed
# status 0
# delete *_2026-01-01.tar.gz
# delete *_2026-01-02.tar.gz
# delete -rf_2026-01-01.tar.gz
# delete -rf_2026-01-02.tar.gz
# delete .hid_2026-01-01.tar.gz
# delete .hid_2026-01-02.tar.gz
# delete [a]_2026-01-01.tar.gz
# delete my  db_2026-01-01.tar.gz
# delete my  db_2026-01-02.tar.gz
# kept 0, deleted 9
#
not ok 7 other files, directories and impossible dates are never touched
# (from function `out' in file ./prune.bats, line 11,
#  in test file ./prune.bats, line 73)
#   `out "delete db_2026-01-01.tar.gz" "keep db_2026-01-02.tar.gz" "kept 1, deleted 1"' failed
# status 0
# delete db_2026-01-01.tar.gz
# delete db_2026-01-02.tar.gz
# kept 0, deleted 2
#
not ok 8 dry run prints the same and deletes nothing
# (from function `out' in file ./prune.bats, line 11,
#  in test file ./prune.bats, line 80)
#   `out "delete db_2026-01-01.tar.gz" "keep db_2026-01-02.tar.gz" "kept 1, deleted 1"' failed
# status 0
# delete db_2026-01-01.tar.gz
# delete db_2026-01-02.tar.gz
# kept 0, deleted 2
#
not ok 9 numbers with leading zeros are decimal
# (in test file ./prune.bats, line 89)
#   `[ "${lines[9]}" = "kept 8, deleted 1" ]' failed
ok 10 empty directory
not ok 11 DIR after -- may start with a dash
# (from function `out' in file ./prune.bats, line 11,
#  in test file ./prune.bats, line 102)
#   `out "delete db_2026-01-01.tar.gz" "keep db_2026-01-02.tar.gz" "kept 1, deleted 1"' failed
# status 0
# kept 0, deleted 0
#
ok 12 invalid usage is refused and deletes nothing

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.