# Merge .env files

Write `env-merge.sh`, a Bash script (Bash 5, GNU coreutils) that merges `.env` files and prints the result.

```
bash env-merge.sh [--export] [--require NAME]... [--] FILE...
```

## Input

Each `FILE` is read line by line. The last line may have no final newline. A line is one of:

- empty, or made only of spaces and tabs: ignored;
- a comment, when the first character that is not a space or a tab is `#`: ignored;
- `NAME=VALUE`, optionally with `export ` (one space) before `NAME`. There are no spaces before
  `export` or `NAME`, or between `NAME` and `=`.

`NAME` is made of ASCII letters, digits and underscores, and does not start with a digit. `VALUE` is everything after the first
`=`, up to the end of the line, and may be empty. If it has at least two characters, and starts and ends with the same quote
(`'` or `"`), those two quotes are removed. Nothing else is interpreted: backslashes, `#`, `$HOME`, `$(date)`, backquotes and
inner quotes are plain text. **Nothing in the files is ever executed or expanded.**

If a name appears more than once, in the same file or in different ones, the last value wins.

## Output

One line per name, sorted by name in byte order (`LC_ALL=C`):

- without `--export`: `NAME=VALUE`, with the value as it is;
- with `--export`: `export NAME='VALUE'`, where each `'` of the value is written `'\''`, so that the output can be read back
  by a shell.

Without any name, nothing is printed. The exit status is 0.

## Errors

In all these cases nothing is printed to standard output.

Exit status 2, with a message of your choice on standard error, for: an unknown option, `--require` without a name, no `FILE`, a
`FILE` that is not a readable regular file.

Exit status 1, with exactly these lines on standard error:

- `FILE:LINE: invalid line` for **every** line of every file that does not follow the rules above, in the order in which they
  are read (`FILE` as given on the command line, `LINE` from 1);
- if there are none: `missing: NAME` for each `--require` whose name has no value in the result, in the order given. An empty
  value counts as missing.

Options may come before or after the files. After `--`, every argument is a `FILE`, even if it starts with `-`.
