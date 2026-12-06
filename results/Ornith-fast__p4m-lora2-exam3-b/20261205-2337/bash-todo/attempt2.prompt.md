The tests failed:
```
1..9
ok 1 add and list
ok 2 an empty list prints nothing
ok 3 the text is cleaned and kept exactly
ok 4 empty texts
ok 5 done, list --all and clear
ok 6 remove, and new ids after the largest one
not ok 7 ids are checked before anything changes
# (from function `show' in file ./todo.bats, line 12,
#  from function `out' in file ./todo.bats, line 13,
#  in test file ./todo.bats, line 73)
#   `todo list; out "2. [ ] b"' failed
# status 0
# out:
# err:
ok 8 the file can be chosen
ok 9 usage errors

```
Fix the code so all tests pass.

Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.