//
// This is only a SKELETON file for the 'Word Search' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

class WordSearch {
  constructor(puzzle) {
    // Accept the grid whether it is given as an array of strings or as an
    // array of arrays of single-character strings. Normalize it to a grid of
    // strings so the search logic is simple and consistent.
    if (Array.isArray(puzzle) && typeof puzzle[0] === 'string') {
      this.grid = puzzle;
    } else if (Array.isArray(puzzle) && Array.isArray(puzzle[0])) {
      this.grid = puzzle.map((row) => row.join(''));
    } else if (puzzle && typeof puzzle === 'object' && Array.isArray(puzzle.grid)) {
      this.grid = puzzle.grid;
    } else {
      this.grid = puzzle;
    }
  }

  find(word) {
    const grid = this.grid;
    const rows = grid.length;
    if (rows === 0) {
      throw new Error('Word not in puzzle');
    }
    const cols = grid[0].length;

    // All 8 directions as [columnDelta, rowDelta].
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
        // Only start searching where the first letter matches.
        if (grid[r][c] !== word[0]) {
          continue;
        }

        for (const [dc, dr] of directions) {
          let found = true;

          for (let i = 1; i < word.length; i++) {
            const nr = r + dr * i;
            const nc = c + dc * i;

            // Out of bounds -> not a valid match in this direction.
            if (nr < 0 || nr >= rows || nc < 0 || nc >= cols) {
              found = false;
              break;
            }

            // Letter doesn't match -> not a valid match in this direction.
            if (grid[nr][nc] !== word[i]) {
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
