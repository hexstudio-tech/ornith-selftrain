The tests failed:
```
napshots/./prune.sh: line 187: unexpected EOF while looking for matching `)'
not ok 2 weekly uses ISO weeks, also across the year boundary
# (from function `out' in file ./prune.bats, line 11,
#  in test file ./prune.bats, line 32)
#   `out "delete db_2025-12-28.tar.gz" "delete db_2025-12-29.tar.gz" "delete db_2026-01-01.tar.gz" \' failed
# status 2
#
# /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/bash-prune-snapshots/./prune.sh: line 187: unexpected EOF while looking for matching `)'
not ok 3 monthly skips empty months without counting them
# (from function `out' in file ./prune.bats, line 11,
#  in test file ./prune.bats, line 39)
#   `out "delete db_2025-03-10.tar.gz" "keep db_2025-03-20.tar.gz" "keep db_2025-07-01.tar.gz" \' failed
# status 2
#
# /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/bash-prune-snapshots/./prune.sh: line 187: unexpected EOF while looking for matching `)'
not ok 4 rules are combined as a union
# (from function `out' in file ./prune.bats, line 11,
#  in test file ./prune.bats, line 46)
#   `out "delete db_2026-01-15.tar.gz" "keep db_2026-01-31.tar.gz" "delete db_2026-02-10.tar.gz" \' failed
# status 2
#
# /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/bash-prune-snapshots/./prune.sh: line 187: unexpected EOF while looking for matching `)'
not ok 5 each name is its own group, even when one is a prefix of another
# (from function `out' in file ./prune.bats, line 11,
#  in test file ./prune.bats, line 53)
#   `out "delete db_2026-01-01.tar.gz" "keep db_2026-01-02.tar.gz" "delete db_eu_2026-01-01.tar.gz" \' failed
# status 2
#
# /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/bash-prune-snapshots/./prune.sh: line 187: unexpected EOF while looking for matching `)'
not ok 6 names with spaces, glob characters, leading dash and dot
# (from function `out' in file ./prune.bats, line 11,
#  in test file ./prune.bats, line 61)
#   `out "delete *_2026-01-01.tar.gz" "keep *_2026-01-02.tar.gz" "delete -rf_2026-01-01.tar.gz" "keep -rf_2026-01-02.tar.gz" \' failed
# status 2
#
# /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/bash-prune-snapshots/./prune.sh: line 187: unexpected EOF while looking for matching `)'
not ok 7 other files, directories and impossible dates are never touched
# (from function `out' in file ./prune.bats, line 11,
#  in test file ./prune.bats, line 73)
#   `out "delete db_2026-01-01.tar.gz" "keep db_2026-01-02.tar.gz" "kept 1, deleted 1"' failed
# status 2
#
# /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/bash-prune-snapshots/./prune.sh: line 187: unexpected EOF while looking for matching `)'
not ok 8 dry run prints the same and deletes nothing
# (from function `out' in file ./prune.bats, line 11,
#  in test file ./prune.bats, line 80)
#   `out "delete db_2026-01-01.tar.gz" "keep db_2026-01-02.tar.gz" "kept 1, deleted 1"' failed
# status 2
#
# /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/bash-prune-snapshots/./prune.sh: line 187: unexpected EOF while looking for matching `)'
not ok 9 numbers with leading zeros are decimal
# (in test file ./prune.bats, line 87)
#   `[ "$status" -eq 0 ]' failed
not ok 10 empty directory
# (from function `out' in file ./prune.bats, line 11,
#  in test file ./prune.bats, line 94)
#   `out "kept 0, deleted 0"' failed
# status 2
#
# /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/bash-prune-snapshots/./prune.sh: line 187: unexpected EOF while looking for matching `)'
not ok 11 DIR after -- may start with a dash
# (from function `out' in file ./prune.bats, line 11,
#  in test file ./prune.bats, line 102)
#   `out "delete db_2026-01-01.tar.gz" "keep db_2026-01-02.tar.gz" "kept 1, deleted 1"' failed
# status 2
#
# /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/bash-prune-snapshots/./prune.sh: line 187: unexpected EOF while looking for matching `)'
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