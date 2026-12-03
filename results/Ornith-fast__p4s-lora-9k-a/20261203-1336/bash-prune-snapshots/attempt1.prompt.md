# Task

# Prune snapshots

Write `prune.sh`, a Bash script (Bash 5, GNU coreutils) that deletes old backup snapshots according to a retention policy.

```
bash prune.sh [--dry-run] [--daily N] [--weekly N] [--monthly N] [--] DIR
```

## Snapshots

A snapshot is a regular file directly inside `DIR` (not in a subdirectory) named `<name>_YYYY-MM-DD.tar.gz`, where
`<name>` is not empty and the date exists in the calendar. `<name>` may contain spaces, underscores, dots, glob
characters such as `*` and `[`, and may start with `-` or `.`; it never contains a newline.
Everything else in `DIR` (other files, directories, impossible dates such as `2026-02-30`) is never touched and never printed.

## Retention

Snapshots with the same `<name>` form a group, and the policy applies to each group on its own. A snapshot is kept if
at least one rule keeps it:

- `--daily N`: the N newest snapshots of the group;
- `--weekly N`: look at the N most recent ISO 8601 weeks (Monday to Sunday) that contain at least one snapshot of the
  group, and keep the newest snapshot of each;
- `--monthly N`: the same with calendar months.

Weeks and months without snapshots do not count towards N. A missing option counts as 0. All other snapshots of the
group are deleted. With `--dry-run` nothing is deleted, but the output is the same.

## Output

On standard output, one line per snapshot, `keep <file name>` or `delete <file name>` (the file name without `DIR`),
sorted by file name in byte order (`LC_ALL=C`). Then a last line: `kept K, deleted D`. With no snapshots, only
`kept 0, deleted 0` is printed. The exit status is 0.

## Invalid usage

In these cases print a message to standard error, print nothing to standard output, delete nothing and exit with status 2:

- an unknown option, or an option without its value;
- N is not made only of decimal digits (leading zeros are allowed: `08` is eight);
- all three counts are 0 (this would delete everything);
- `DIR` is missing, is not a directory, or there is more than one.

Options and `DIR` may come in any order. After `--`, every argument is a `DIR`, even if it starts with `-`.


# Editable files

prune.sh
```
#!/usr/bin/env bash

echo "Implement this script" >&2
exit 1
```


Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.