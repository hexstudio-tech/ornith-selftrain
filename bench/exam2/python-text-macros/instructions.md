# Text macros

Write `expand(lines)`, which takes a list of strings (lines without the final newline) and returns the list of output lines.

## Directives

A line that starts with `#define ` or `#undef ` (with the space) is a directive and produces no output.

- `#define NAME TEXT` defines a macro. `NAME` goes up to the next space, and `TEXT` is everything after that one space: it
  may be empty and its other spaces are kept. `#define NAME` without a second space defines an empty macro.
- `#undef NAME` removes a macro. `NAME` is the rest of the line.

A name is made of ASCII letters, digits and underscores, and does not start with a digit. Names are case-insensitive:
`Host`, `HOST` and `host` are the same macro.

All other lines, including the ones that start with `#` in any other way, are text.

## Expansion

In a line of text, `{NAME}` is replaced by the text of the macro, `{{` by `{` and `}}` by `}`, reading from left to right.
What was inserted is never expanded again.

The `TEXT` of a definition is expanded in the same way, **once, when it is defined**: changing a macro later does not change
the macros that used it. A definition may use the previous value of the same name: `#define path {path}:/opt`.

## Errors

Raise `MacroError` with the attributes `line` (the line number, from 1) and `reason`; `str(error)` is
`line 3: unknown macro: port`. A line is read from left to right and the first problem is reported. The reasons are:

- `unknown macro: X` for `{X}` or `#undef X` when the macro does not exist, with X as written in the line;
- `invalid name: X` when X is not a name, in a directive or between braces (`{}` gives `invalid name: ` with nothing after
  the space). In `#define` the name is checked before the text;
- `unclosed brace` for a `{` without a `}` after it;
- `unexpected closing brace` for a `}` that closes nothing and is not doubled.

Inside braces the name goes up to the first `}`, whatever is in between.
