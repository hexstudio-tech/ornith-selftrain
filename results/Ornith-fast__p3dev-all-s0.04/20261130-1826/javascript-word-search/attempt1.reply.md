path/to/file
```javascript
//
// This is only a SKELETON file for the 'Word Search' exercise. It's been provided as a
// Convenience to get you started writing code faster.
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
      results[word] = this.search(word);
    }

    return results;
  }

  search(word) {
    const directions = [
      [0, 1],   // left to right
      [0, -1],  // right to left
      [1, 0],   // top to bottom
      [-1, 0],  // bottom to top
      [1, 1],   // diagonal down-right
      [1, -1],  // diagonal down-left
      [-1, 1],  // diagonal up-right
      [-1, -1], // diagonal up-left
    ];

    for (let r = 0; r < this.rows; r++) {
      for (let c = 0; c < this.cols; c++) {
        for (const [dr, dc] of directions) {
          const result = this.checkWord(word, r, c, dr, dc);
          if (result) {
            return result;
          }
        }
      }
    }

    return { start: { row: 0, column: 0 }, end: { row: 0, column: 0 } };
  }

  checkWord(word, r, c, dr, dc) {
    const len = word.length;

    const endR = r + dr * (len - 1);
    const endC = c + dc * (len - 1);

    if (endR < 0 || endR >= this.rows || endC < 0 || endC >= this.cols) {
      return null;
    }

    for (let i = 0; i < len; i++) {
      const cr = r + dr * i;
      const cc = c + dc * i;
      if (this.grid[cr][cc] !== word[i]) {
        return null;
      }
    }

    return {
      start: { row: r + 1, column: c + 1 },
      end: { row: endR + 1, column: endC + 1 },
    };
  }
}

export default WordSearch;
```