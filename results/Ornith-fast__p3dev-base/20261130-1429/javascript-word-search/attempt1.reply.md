Looking at this task, I need to implement a `WordSearch` class that:
1. Stores the puzzle grid in the constructor
2. Searches for a word in all 8 directions (horizontal, vertical, diagonal, both directions)
3. Returns the 1-based `start` and `end` positions

Let me write the implementation:

path/word-search.js
```javascript
//
// This is only a SKELETON file for the 'Word Search' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

class WordSearch {
  constructor(puzzle) {
    this.puzzle = puzzle;
  }

  find(word) {
    const rows = this.puzzle.length;
    const cols = this.puzzle[0].length;

    // All 8 directions as [columnDelta, rowDelta]
    const directions = [
      [1, 0],    // right
      [-1, 0],   // left
      [0, 1],    // down
      [0, -1],   // up
      [1, 1],    // down-right
      [1, -1],   // up-right
      [-1, 1],   // down-left
      [-1, -1],  // up-left
    ];

    for (let r = 0; r < rows; r++) {
      for (let c = 0; c < cols; c++) {
        // Only start searching where the first letter matches
        if (this.puzzle[r][c] !== word[0]) {
          continue;
        }

        for (const [dc, dr] of directions) {
          let found = true;

          for (let i = 1; i < word.length; i++) {
            const nr = r + dr * i;
            const nc = c + dc * i;

            // Out of bounds -> not a valid match in this direction
            if (nr < 0 || nr >= rows || nc < 0 || nc >= cols) {
              found = false;
              break;
            }

            // Letter doesn't match -> not a valid match in this direction
            if (this.puzzle[nr][nc] !== word[i]) {
              found = false;
              break;
            }
          }

          if (found) {
            return {
              start: { row: r + 1, column: c + 1 },
              end: {
                row: r + dr * (word.length - 1) + 1,
                column: c + dc * (word.length - 1) + 1,
              },
            };
          }
        }
      }
    }

    throw new Error('Word not in puzzle');
  }
}

export default WordSearch;
```