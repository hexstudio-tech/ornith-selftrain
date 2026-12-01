Let me implement a word search solver.

The WordSearch class needs:
- constructor(grid) - store the grid
- find(words) - return an object mapping each word to {start: {row, column}, end: {row, column}}

Let me think about the coordinate system. Based on typical exercism word-search:
- row is 1-indexed
- column is 1-indexed
- start and end are {row, column}

Let me implement.

Directions: 8 directions (horizontal left-right, right-left, vertical up-down, down-up, 4 diagonals).

Let me write the code.

```javascript
class WordSearch {
  constructor(grid) {
    this.grid = grid;
    this.rows = grid.length;
    this.cols = grid[0] ? grid[0].length : 0;
  }

  find(words) {
    const results = {};
    const directions = [
      [0, 1], [0, -1],
      [1, 0], [-1, 0],
      [1, 1], [1, -1],
      [-1, 1], [-1, -1],
    ];

    for (const word of words) {
      results[word] = this.search(word);
    }
    return results;
  }

  search(word) {
    for (let r = 0; r < this.rows; r++) {
      for (let c = 0; c < this.cols; c++) {
        for (const [dr, dc] of this.directions) {
          const end = this.check(word, r, c, dr, dc);
          if (end) {
            return {
              start: { row: r + 1, column: c + 1 },
              end: { row: end.row + 1, column: end.column + 1 },
            };
          }
        }
      }
    }
    return { start: { row: -1, column: -1 }, end: { row: -1, column: -1 } };
  }

  check(word, r, c, dr, dc) {
    for (let i = 0; i < word.length; i++) {
      const nr = r + i * dr;
      const nc = c + i * dc;
      if (nr < 0 || nr >= this.rows || nc < 0 || nc >= this.cols) {
        return null;
      }
      if (this.grid[nr][nc] !== word[i]) {
        return null;
      }
    }
    return { row: r + (word.length - 1) * dr, column: c + (word.length - 1) * dc };
  }
}
```

This looks good. Let me finalize.