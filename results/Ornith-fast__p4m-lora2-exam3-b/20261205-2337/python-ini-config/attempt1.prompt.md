# Task

# INI config

Implement `parse(text) -> dict[str, dict[str, str]]` in `ini_config.py`, which reads an INI file into sections of keys.

## Lines

- `[name]` starts a section; the name is the text between the brackets with spaces around it removed. A line starting with
  `[` without a closing `]` at its end is the error `unclosed section header`.
- `key = value` sets a key in the current section. The key is the text before the first `=`, the value the text after it,
  both with spaces around them removed. Keys are case-insensitive and stored in lower case; section names keep their case.
- Keys before the first section belong to the section `DEFAULT`, which is in the result only if it has keys.
- A line whose first non-space character is `;` or `#` is a comment. Empty lines are ignored.
- A line that starts with a space or a tab and comes right after a key line (or after another such line) continues the
  value: its text, with spaces around it removed, is added to the value after a `\n`. Anywhere else, such a line is read as
  a normal line.
- Any other line without `=` is the error `missing '='`.
- A section listed twice is the error `duplicate section: NAME`; a key set twice in the same section is `duplicate key: KEY`
  (with the key in lower case).

## References

After reading, values are expanded: `${key}` is replaced by the value of a key of the same section, `${section:key}` by a
key of another section, and `$$` by `$`. A `$` followed by anything else is kept as it is. Keys are looked up in lower case;
if a key is not in the section, it is looked up in `DEFAULT`. Referenced values are expanded too.

Errors while expanding: `unknown reference: ${...}` (the reference as written) and `reference cycle`. Keys are expanded in
file order and references from left to right, depth first. The line of an unknown reference is the line of the key whose
value contains it; the line of a cycle is the line of the key that is reached a second time.

## Errors

All errors raise `ConfigError`, with attributes `line` (from 1) and `reason`, and `str(error)` is `line N: reason`. When the
file has several errors, the first line with an error is reported; the reading errors come before the expanding ones.


# Editable files

ini_config.py
```
class ConfigError(Exception):
    pass


def parse(text):
    pass
```


Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.