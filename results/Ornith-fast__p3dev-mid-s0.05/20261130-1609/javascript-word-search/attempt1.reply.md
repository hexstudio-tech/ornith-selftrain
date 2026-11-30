path/to/file.js
```js
//
// This is only a SKELETON file for the 'Word Search' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

class WordSearch {
  constructor(grid) {
    this.grid = grid;
    this.rows = grid.length;
    this.cols = grid[0].length;
    this.directions = [
      [0, 1],   // left-to-right
      [0, -1],  // right-to-left
      [1, 0],   // top-to-bottom
      [-1, 0],  // bottom-to-top
      [1, 1],   // diagonal down-right
      [1, -1],  // diagonal down-left
      [-1, 1],  // diagonal up-right
      [-1, -1], // diagonal up-left
    ];
  }

  find(words) {
    const results = {};

    for (const word of words) {
      let found = null;

      search:
      for (let r = 0; r < this.rows; r++) {
        for (let c = 0; c < this.cols; c++) {
          for (const [dr, dc] of this.directions) {
            // Quick check that the word fits within the grid bounds.
            const lastR = r + (word.length - 1) * dr;
            const lastC = c + (word.length - 1) * dc;
            if (lastR < 0 || lastR >= this.rows) continue;
            if (lastC < 0 || lastC >= this.cols) continue;

            let ok = true;
            for (let i = 0; i < word.length; i++) {
              const nr = r + i * dr;
              const nc = c + i * dc;
              if (this.grid[nr][nc] !== word[i]) {
                ok = false;
                break;
              }
            }

            if (ok) {
              found = {
                start: { line: r + 1, column: c + 1 },
                end: { line: lastR + 1, column: lastC + 1 },
              };
              break search;
            }
          }
        }
      }

      results[word] = found;
    }

    return results;
  }
}

export default WordSearch;
```