Let me implement a word search solver.

The word search puzzle is a grid of letters. I need to find words in all 8 directions:
- Left-to-right (horizontal)
- Right-to-left (horizontal)
- Top-to-bottom (vertical)
- Bottom-to-top (vertical)
- 4 diagonal directions

For each word, I return the location of the first and last letter. The format is typically `{ start: { row, column }, end: { row, column } }`.

Let me think about the coordinate system. Rows and columns are 1-indexed based on typical word search exercises.

Let me write the code.

```javascript
class WordSearch {
  constructor(grid) {
    this.grid = grid.split('\n').map(line => line.split(''));
    this.rows = this.grid.length;
    this.cols = this.grid[0].length;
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

    for (let r = 0; r < this.rows; r++) {
      for (let c = 0; c < this.cols; c++) {
        for (const [dr, dc] of directions) {
          // Check if word fits
          let endR = r + dr * (word.length - 1);
          let endC = c + dc * (word.length - 1);
          if (endR < 0 || endR >= this.rows || endC < 0 || endC >= this.cols) continue;
          
          // Extract letters
          let result = '';
          for (let i = 0; i < word.length; i++) {
            result += this.grid[r + dr * i][c + dc * i];
          }
          
          if (result === word) {
            return {
              start: { row: r + 1, column: c + 1 },
              end: { row: endR + 1, column: endC + 1 },
            };
          }
        }
      }
    }
    return { error: `Word not found: ${word}` };
  }
}
```

Wait, I need to handle the constructor and find method properly. Let me finalize.