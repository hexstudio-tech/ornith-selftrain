The tests failed:
```
1..12
not ok 1 daily keeps the newest N and deletes the rest
# (in test file ./prune.bats, line 23)
#   `[ ! -e d/db_2026-01-01.tar.gz ]' failed
ok 2 weekly uses ISO weeks, also across the year boundary
ok 3 monthly skips empty months without counting them
ok 4 rules are combined as a union
ok 5 each name is its own group, even when one is a prefix of another
not ok 6 names with spaces, glob characters, leading dash and dot
# (in test file ./prune.bats, line 64)
#   `[ "$(ls -A d | wc -l)" -eq 5 ]' failed
ok 7 other files, directories and impossible dates are never touched
ok 8 dry run prints the same and deletes nothing
ok 9 numbers with leading zeros are decimal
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