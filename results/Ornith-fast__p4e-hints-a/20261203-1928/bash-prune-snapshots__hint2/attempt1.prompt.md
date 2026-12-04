The tests failed:
```
sh: line 70: 10#: invalid integer constant (error token is "10#")
# /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/bash-prune-snapshots/./prune.sh: line 71: 10#: invalid integer constant (error token is "10#")
# /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/bash-prune-snapshots/./prune.sh: line 197: syntax error near unexpected token `done'
# /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/bash-prune-snapshots/./prune.sh: line 197: `done'
not ok 8 dry run prints the same and deletes nothing
# (from function `out' in file ./prune.bats, line 11,
#  in test file ./prune.bats, line 80)
#   `out "delete db_2026-01-01.tar.gz" "keep db_2026-01-02.tar.gz" "kept 1, deleted 1"' failed
# status 2
#
# /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/bash-prune-snapshots/./prune.sh: line 70: 10#: invalid integer constant (error token is "10#")
# /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/bash-prune-snapshots/./prune.sh: line 71: 10#: invalid integer constant (error token is "10#")
# /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/bash-prune-snapshots/./prune.sh: line 197: syntax error near unexpected token `done'
# /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/bash-prune-snapshots/./prune.sh: line 197: `done'
not ok 9 numbers with leading zeros are decimal
# (in test file ./prune.bats, line 87)
#   `[ "$status" -eq 0 ]' failed
not ok 10 empty directory
# (from function `out' in file ./prune.bats, line 11,
#  in test file ./prune.bats, line 94)
#   `out "kept 0, deleted 0"' failed
# status 2
#
# /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/bash-prune-snapshots/./prune.sh: line 70: 10#: invalid integer constant (error token is "10#")
# /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/bash-prune-snapshots/./prune.sh: line 71: 10#: invalid integer constant (error token is "10#")
# /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/bash-prune-snapshots/./prune.sh: line 110: name_of: bad array subscript
# /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/bash-prune-snapshots/./prune.sh: line 111: group_bases: bad array subscript
# /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/bash-prune-snapshots/./prune.sh: line 114: group_bases["$n"]: bad array subscript
# /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/bash-prune-snapshots/./prune.sh: line 197: syntax error near unexpected token `done'
# /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/bash-prune-snapshots/./prune.sh: line 197: `done'
not ok 11 DIR after -- may start with a dash
# (from function `out' in file ./prune.bats, line 11,
#  in test file ./prune.bats, line 102)
#   `out "delete db_2026-01-01.tar.gz" "keep db_2026-01-02.tar.gz" "kept 1, deleted 1"' failed
# status 2
#
# /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/bash-prune-snapshots/./prune.sh: line 70: 10#: invalid integer constant (error token is "10#")
# /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/bash-prune-snapshots/./prune.sh: line 71: 10#: invalid integer constant (error token is "10#")
# /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/bash-prune-snapshots/./prune.sh: line 110: name_of: bad array subscript
# /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/bash-prune-snapshots/./prune.sh: line 111: group_bases: bad array subscript
# /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/bash-prune-snapshots/./prune.sh: line 114: group_bases["$n"]: bad array subscript
# /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/bash-prune-snapshots/./prune.sh: line 197: syntax error near unexpected token `done'
# /home/david/ai_workspace/ai-training/ornith-selftrain/bench/.work/bash-prune-snapshots/./prune.sh: line 197: `done'
ok 12 invalid usage is refused and deletes nothing

```
A reviewer read your last answer and left these notes:
- prune.sh, lines 191-197: is every `if` closed?
- prune.sh, lines 109, 190 and 213: for which files does this condition skip the rest of the loop?
- prune.sh, lines 69-71: what is the value of these variables when the option is not given?
- prune.sh, line 125: what happens here to a file name that contains a space or a `*`?
- prune.sh, line 103: what does `find` do when DIR starts with a dash?

Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.