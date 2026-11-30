Looking at this problem, I need to implement a `WordSearch` class that:
1. Takes a grid of letters in the constructor
2. Searches for words in all 8 directions (horizontal, vertical, diagonal, both ways)
3. Returns the 1-indexed start and end positions of each word

Let me implement this:

path/word-search.js
```javascript
//
// This is only a SKELETON file for the 'Word Search' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

class WordSearch {
  constructor(puzzle) {
    this.puzzle = puzzle;
    this.rows = puzzle.length;
    this.cols = puzzle.length > 0 ? puzzle[0].length : 0;
  }

  find(word) {
    const directions = [
      [0, 1],    // left-to-right
      [0, -1],   // right-to-left
      [1, 0],    // top-to-bottom
      [-1, 0],   // bottom-to-top
      [1, 1],    // diagonal down-right
      [1, -1],   // diagonal down-left
      [-1, 1],   // diagonal up-right
      [-1, -1],  // diagonal up-left
    ];

    for (let row = 0; row < this.rows; row++) {
      for (let col = 0; col < this.cols; col++) {
        for (const [dRow, dCol] of directions) {
          const result = this.matchAt(word, row, col, dRow, dCol);
          if (result) {
            return result;
          }
        }
      }
    }

    return undefined;
  }

  matchAt(word, startRow, startCol, dRow, dCol) {
    for (let i = 0; i < word.length; i++) {
      const row = startRow + i * dRow;
      const col = startCol + i * dCol;

      if (row < 0 || row >= this.rows || col < 0 || col >= this.cols) {
        return null;
      }

      if (this.puzzle[row][col] !== word[i]) {
        return null;
      }
    }

    const start = { row: startRow + 1, column: startCol + 1 };
    const end = {
      row: startRow + (word.length - 1) * dRow + 1,
      column: startCol + (word.length - 1) * dCol + 1,
    };

    return { start, end };
  }
}

export default WordSearch;
```