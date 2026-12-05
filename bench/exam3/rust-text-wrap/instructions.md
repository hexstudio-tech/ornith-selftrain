# Text wrap

Implement `wrap(text, width) -> Vec<String>` and `justify(text, width) -> Vec<String>`. Lengths are counted in characters
(`char`), not bytes. Both functions panic if `width` is 0.

## Wrap

- Paragraphs are separated by one or more blank lines (lines that are empty or contain only whitespace). In the result,
  paragraphs are separated by exactly one empty string; there are no empty strings at the start or at the end.
- Inside a paragraph, words are separated by any whitespace, line breaks included.
- Lines are filled greedily: a word goes on the current line if the line stays within `width` with one space before the
  word, otherwise it starts a new line.
- A word longer than `width` starts a new line (unless the current line is empty) and is cut into pieces of `width`
  characters, each on its own line; the last piece is a normal line that the next words can continue.

## Justify

The same lines as `wrap`, then every line except the last one of each paragraph is widened to exactly `width` characters by
adding spaces between its words: the gaps differ by at most one space, and the wider gaps come first. A line with a single
word is left as it is.
