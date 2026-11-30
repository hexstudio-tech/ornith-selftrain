Let me implement a word search solver.

The `WordSearch` class takes a grid in the constructor and has a `find` method that searches for words.

Let me think about the interface. The constructor takes the grid (array of strings). The `find` method takes a list of words and returns their locations.

Looking at typical exercism word-search:

```js
constructor(grid) {
  this.grid = grid;
  this.rows = grid.length;
  this.cols = grid[0].length;
}

find(words) {
  const results = {};
  const directions = [
    [0, 1], [0, -1], [1, 0], [-1, 0],
    [1, 1], [1, -1], [-1, 1], [-1, -1]
  ];
  
  for (const word of words) {
    let found = null;
    for (let r = 0; r < this.rows && !found; r++) {
      for (let c = 0; c < this.cols && !found; c++) {
        for (const [dr, dc] of directions) {
          // check
          let ok = true;
          for (let i = 0; i < word.length; i++) {
            const nr = r + i * dr;
            const nc = c + i * dc;
            if (nr < 0 || nr >= this.rows || nc < 0 || nc >= this.cols) { ok = false; break; }
            if (this.grid[nr][nc] !== word[i]) { ok = false; break; }
          }
          if (ok) {
            found = {
              start: { line: r + 1, column: c + 1 },
              end: { line: r + (word.length - 1) * dr + 1, column: c + (word.length - 1) * dc + 1 }
            };
            break;
          }
        }
      }
    }
    results[word] = found;
  }
  return results;
}
```

This matches the exercism expected output format where each word maps to `{ start: { line, column }, end: { line, column } }`.

Let me write the complete file.