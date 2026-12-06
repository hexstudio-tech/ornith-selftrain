# Task

# Todo

Write `todo.sh`, a to-do list kept in a text file: `$TODO_FILE`, or `todo.txt` in the current directory if that variable
is unset or empty. A missing file is an empty list; the file is created when something is saved.

## File

One task per line: `ID<TAB>STATE<TAB>TEXT`, with `STATE` either `open` or `done`, in increasing order of `ID`.

## Commands

- `todo.sh add WORD...`: the words joined by single spaces are the text; tabs and line breaks in it become spaces, and
  spaces at both ends are removed. The new id is 1 more than the largest id in the file (1 for an empty list). Prints
  `added ID`. An empty text is the error `todo: empty text`.
- `todo.sh list [--all]`: prints the open tasks as `ID. [ ] TEXT`; with `--all` also the done ones, as `ID. [x] TEXT`,
  in order of id. Nothing is printed for an empty list.
- `todo.sh done ID...` marks tasks as done (marking a done task again is fine); `todo.sh rm ID...` removes them. They print
  nothing.
- `todo.sh clear` removes the done tasks and prints `removed K`.

The text is stored and printed exactly: `%`, `\`, `*` and words like `-n` or `-e` are just text.

## Errors

- an ID that is not a whole number written without leading zeros and at least 1: `todo: bad id ID`;
- an ID that is not in the list: `todo: no task ID`.

For `done` and `rm` all ids are checked first, in order, and the first problem is reported; on error the file is not
changed. Errors are written to standard error with exit status 1. A missing or unknown command, or wrong arguments (an
option other than `--all` for `list`, any argument for `clear`, no id for `done` or `rm`), print a usage message on
standard error with exit status 2.


# Editable files

todo.sh
```
#!/usr/bin/env bash

echo "Implement me" >&2
exit 1
```


Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.