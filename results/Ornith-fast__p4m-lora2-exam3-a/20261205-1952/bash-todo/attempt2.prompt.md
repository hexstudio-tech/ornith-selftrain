The tests failed:
```
1..9
not ok 1 add and list
# (from function `show' in file ./todo.bats, line 12,
#  from function `out' in file ./todo.bats, line 13,
#  in test file ./todo.bats, line 21)
#   `todo list; out "1. [ ] buy milk" "2. [ ] call Bob"' failed
# status 0
# out: 1. [ ] buy milk
# 2. [ ]
# err:
ok 2 an empty list prints nothing
not ok 3 the text is cleaned and kept exactly
# (from function `show' in file ./todo.bats, line 12,
#  from function `out' in file ./todo.bats, line 13,
#  in test file ./todo.bats, line 35)
#   `todo list; out "1. [ ] tabs and new line" '2. [ ] 100% a\nb * -n -e' "3. [ ] -- x"' failed
# status 0
# out: 1. [ ] tabs and new line
# 2. [ ]
# 3. [ ]
# err:
not ok 4 empty texts
# (from function `show' in file ./todo.bats, line 12,
#  from function `err' in file ./todo.bats, line 15,
#  in test file ./todo.bats, line 39)
#   `todo add; err "todo: empty text"' failed
# status 2
# out:
# err: Usage: todo.sh COMMAND [ARGS]
#   add WORD...        add a new task
#   list [--all]       list tasks
#   done ID...         mark tasks done
#   rm ID...           remove tasks
#   clear              remove done tasks
not ok 5 done, list --all and clear
# (from function `show' in file ./todo.bats, line 12,
#  from function `out' in file ./todo.bats, line 13,
#  in test file ./todo.bats, line 48)
#   `todo list; out "1. [ ] a" "3. [ ] c"' failed
# status 0
# out: 1. [ ] a
# 2. [x]
# 3. [ ]
# 4. [x]
# err:
not ok 6 remove, and new ids after the largest one
# (from function `show' in file ./todo.bats, line 12,
#  from function `out' in file ./todo.bats, line 13,
#  in test file ./todo.bats, line 58)
#   `todo list; out "2. [ ] b"' failed
# status 0
# out: 2. [ ]
# err:
not ok 7 ids are checked before anything changes
# (from function `show' in file ./todo.bats, line 12,
#  from function `out' in file ./todo.bats, line 13,
#  in test file ./todo.bats, line 73)
#   `todo list; out "2. [ ] b"' failed
# status 0
# out: 2. [ ]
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