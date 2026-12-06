# Task

# Log report

Write `log-report.sh`, which summarises web server logs.

```
log-report.sh [-n N] [-s] [--] [FILE...]
```

Files are read in order; with no file, or with the file name `-`, standard input is read.

## Lines

A valid line has exactly five fields separated by one or more spaces: `TIME METHOD PATH STATUS BYTES`, where `STATUS` is
three digits and `BYTES` is digits or `-` (which counts as 0). For example:

```
2026-03-01T10:00:00 GET /index.html?ref=x 200 512
```

Any other line (empty lines included) is skipped. If some lines were skipped, the last thing written to standard error is
`skipped K bad lines` (`skipped 1 bad line` for one).

## Output

By default, one line per path: `COUNT BYTES PATH`, where the path is the `PATH` field without its query string (from the
first `?`), `COUNT` the number of valid lines with that path and `BYTES` the sum of their bytes. Lines are sorted by count,
largest first, then by path in byte order. Only the first `N` lines are written (`-n N`, default 10, `N` a whole number
of at least 1).

With `-s`, the output is instead one line per status class that appears, `2xx COUNT`, sorted by class.

Paths are printed exactly as they are, even if they contain `*`, `%`, `\` or start with `-`.

## Errors

- an unknown option, `-n` without a valid number: a usage message on standard error, exit status 2, nothing on standard
  output;
- a file that cannot be read: `log-report.sh: cannot read FILE` on standard error, exit status 1, nothing on standard
  output.

Otherwise the exit status is 0, also when every line was bad.


# Editable files

log-report.sh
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