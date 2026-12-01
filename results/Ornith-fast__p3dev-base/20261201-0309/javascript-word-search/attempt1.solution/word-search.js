//
// This is only a SKELETON file for the 'Word Search' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

class WordSearch {
  constructor(grid) {
    this.grid = grid;
  }

  find(word) {
    const directions = [
      [0, 1],    // right
      [0, -1],   // left
      [1, 0],    // down
      [-1, 0],   // up
      [1, 1],    // down-right
      [1, -1],   // down-left
      [-1, 1],   // up-right
      [-1, -1],  // up-left
    ];

    const rows = this.grid.length;
    const cols = this.grid[0].length;

    for (let r = 0; r < rows; r++) {
      for (let c = 0; c < cols; c++) {
        // Only proceed if the first letter matches
        if (this.grid[r][c] !== word[0]) {
          continue;
        }

        for (const [dr, dc] of directions) {
          // Compute the position of the last letter
          const endR = r + dr * (word.length - 1);
          const endC = c + dc * (word.length - 1);

          // Make sure the whole word stays within the grid bounds
          if (endR < 0 || endR >= rows || endC < 0 || endC >= cols) {
            continue;
          }

          // Verify every character of the word matches along this direction
          let matches = true;
          for (let i = 0; i < word.length; i++) {
            if (this.grid[r + dr * i][c + dc * i] !== word[i]) {
              matches = false;
              break;
            }
          }

          if (matches) {
            return {
              start: { row: r + 1, column: c + 1 },
              end: { row: endR + 1, column: endC + 1 },
            };
          }
        }
      }
    }

    return null;
  }
}

export default WordSearch;
