# Undo editor

Implement `Editor`, a text buffer with a cursor and unlimited undo/redo.

- `Editor::new()` (empty, cursor 0) and `Editor::from(text: &str)` (cursor at the end). `.text() -> &str`, `.cursor()` (a
  position counted in **characters**, from 0 to the number of characters).
- `.insert(s)`: inserts `s` at the cursor and moves the cursor after it. `.backspace(n)` and `.delete(n)`: remove up to `n`
  characters before / after the cursor (fewer at the edges). `.move_to(pos)`: moves the cursor (clamped to the text).
  `.select_all_replace(s)` replaces the whole text with `s`, cursor at the end.
- `.undo() -> bool` and `.redo() -> bool` (false when there is nothing to undo / redo). Undo restores both the text and the
  cursor as they were before the edit; redo restores them as they were after it. Cursor moves alone are not edits and are
  not undone. Any new edit clears the redo history. An edit that changes nothing (`insert("")`, `backspace` at position 0)
  is not recorded.
- Consecutive `insert` calls of single characters that are not spaces, each right after the previous one (the cursor was
  not moved in between), are **merged** into one undo step: typing `h`, `e`, `y` and undoing once removes `hey`. A space,
  a cursor move, an insert of more than one character, an undo or redo, or any other edit starts a new step.
- Each undo step must store only what changed (the position and the removed/inserted text), not a copy of the whole text.
