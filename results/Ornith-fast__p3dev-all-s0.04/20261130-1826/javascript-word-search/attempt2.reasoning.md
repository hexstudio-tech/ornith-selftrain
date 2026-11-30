The tests expect the output format to be objects with `row` and `column` keys, not arrays. Also, when a word doesn't exist, the result should be `undefined`.

Let me update the code.

Key changes:
1. Return `{ start: { row, column }, end: { row, column } }` format.
2. When word not found, return `undefined`.

Let me write the complete file.