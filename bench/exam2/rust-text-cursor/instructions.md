# Text cursor

Implement a small text buffer that is edited through a cursor. A `Cursor` borrows its `Buffer` mutably; when it goes out
of scope the buffer can be used again.

## Buffer

- `Buffer::new(text)` holds the text; `text()` returns all of it; lines are separated by `'\n'`.
- `line_count()` is the number of `'\n'` plus one, so an empty buffer has one line.
- `cursor_start()` and `cursor_end()` return a cursor before the first character and after the last one.
- `undo()` takes back the last edit that is still there and returns `true`, or returns `false` if there is none. Every call
  to `insert`, `backspace` or `delete` **that changed the text** is one edit. There is no redo.

## Cursor

The cursor sits between two characters (Unicode scalar values, `char`), not bytes.

- `position()` returns `(line, column)`, both from 0; the column counts characters from the start of the line.
- `left()` and `right()` move by one character; a `'\n'` counts as one character, so moving right at the end of a line goes
  to the start of the next one.
- `up()` and `down()` move by one line and keep the column, or go to the end of the line if it is shorter. The cursor does
  not remember the longer column for the next move.
- The four moves return `true` if the cursor moved, and `false` (without moving) if there is no character or line there.
- `insert(text)` puts the text at the cursor and leaves the cursor after it.
- `backspace()` removes and returns the character before the cursor; `delete()` the one after it. They return `None` when
  there is none.
