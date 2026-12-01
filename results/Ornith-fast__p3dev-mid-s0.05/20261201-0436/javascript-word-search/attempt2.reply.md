The tests expect the `constructor` to accept the grid, `find` to return objects with `row`/`column` keys, and `{ fail: undefined }` for missing words.

path/to/file.js
```javascript
//
// This is only a SKELETON file for the 'Word Search' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

class WordSearch {
  constructor(grid) {
    this.grid = grid;
    this.rows = grid.length;
    this.cols = grid.length > 0 ? grid[0].length : 0;
  }

  find(words) {
    const results = {};
    for (const word of words) {
      const result = this.search(word);
      results[word] = result;
    }
    return results;
  }

  search(word) {
    for (let r = 0; r < this.rows; r++) {
      for (let c = 0; c < this.cols; c++) {
        for (const [dr, dc] of WordSearch.DIRECTIONS) {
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
    return { fail: undefined };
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
    return {
      row: r + (word.length - 1) * dr,
      column: c + (word.length - 1) * dc,
    };
  }
}

WordSearch.DIRECTIONS = [
  [0, 1],   // left-to-right
  [0, -1],  // right-to-left
  [1, 0],   // top-to-bottom
  [-1, 0],  // bottom-to-top
  [1, 1],   // diagonal down-right
  [1, -1],  // diagonal down-left
  [-1, 1],  // diagonal up-right
  [-1, -1], // diagonal up-left
];

export default WordSearch;
```