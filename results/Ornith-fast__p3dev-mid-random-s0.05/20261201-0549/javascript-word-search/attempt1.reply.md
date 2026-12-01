Looking at this problem, I need to implement a `WordSearch` class that:
1. Stores the puzzle grid in the constructor
2. Searches for a word in all 8 directions (horizontal, vertical, diagonal, and their reverses)
3. Returns 1-indexed `{ x, y }` positions for the start and end of each word

Let me implement this:

path/word-search.js
```javascript
//
// This is only a SKELETON file for the 'Word Search' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

class WordSearch {
  constructor(grid) {
    this.grid = grid;
  }

  find(word) {
    const rows = this.grid.length;
    const cols = this.grid[0].length;

    // All 8 directions as [dx, dy]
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

    for (let y = 0; y < rows; y++) {
      for (let x = 0; x < cols; x++) {
        if (this.grid[y][x] === word[0]) {
          for (const [dx, dy] of directions) {
            const result = this.checkWord(word, x, y, dx, dy, cols, rows);
            if (result) {
              return result;
            }
          }
        }
      }
    }

    return undefined;
  }

  checkWord(word, startX, startY, dx, dy, cols, rows) {
    const endX = startX + dx * (word.length - 1);
    const endY = startY + dy * (word.length - 1);

    // Check bounds
    if (endX < 0 || endX >= cols || endY < 0 || endY >= rows) {
      return null;
    }

    // Verify each letter matches
    for (let i = 0; i < word.length; i++) {
      const cx = startX + dx * i;
      const cy = startY + dy * i;
      if (this.grid[cy][cx] !== word[i]) {
        return null;
      }
    }

    // Return 1-indexed positions
    return {
      start: { x: startX + 1, y: startY + 1 },
      end: { x: endX + 1, y: endY + 1 },
    };
  }
}

export default WordSearch;
```