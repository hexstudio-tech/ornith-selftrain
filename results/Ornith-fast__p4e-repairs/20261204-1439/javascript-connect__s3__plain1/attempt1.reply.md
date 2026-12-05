connect.js
```javascript
//
// This is only a SKELETON file for the 'Connect' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export class Board {
  constructor(boards) {
    // Parse each row into an array of single-character tokens,
    // discarding the leading indentation and separator spaces.
    this.rows = boards.map((row) =>
      row.split(' ').filter((cell) => cell !== '')
    );
  }

  winner() {
    const rows = this.rows.length;
    if (rows === 0) return '';
    const cols = this.rows[0].length;

    if (this._connected('O', rows, cols)) return 'O';
    if (this._connected('X', rows, cols)) return 'X';
    return '';
  }

  // Returns true if `player` has connected their two goal sides.
  // 'O' connects top row to bottom row, 'X' connects left column to right column.
  _connected(player, rows, cols) {
    const board = this.rows;

    // The six hexagonal neighbours of (r, c).
    // The board is stored so that each successive row is shifted one column
    // to the right, which makes the true hexagonal neighbours:
    //   same row:       (r, c-1), (r, c+1)
    //   row above:      (r-1, c-1), (r-1, c)
    //   row below:      (r+1, c-1), (r+1, c)
    const deltas = [
      [-1, -1],
      [-1, 0],
      [0, -1],
      [0, 1],
      [1, -1],
      [1, 0],
    ];

    const visited = new Set();
    const queue = [];

    // Seed the search with every stone of `player` on the starting edge.
    if (player === 'O') {
      for (let c = 0; c < cols; c++) {
        if (board[0][c] === player) {
          queue.push([0, c]);
          visited.add(`0,${c}`);
        }
      }
    } else {
      for (let r = 0; r < rows; r++) {
        if (board[r][0] === player) {
          queue.push([r, 0]);
          visited.add(`${r},0`);
        }
      }
    }

    while (queue.length > 0) {
      const [r, c] = queue.shift();

      // Reached the opposite edge.
      if (player === 'O' && r === rows - 1) return true;
      if (player === 'X' && c === cols - 1) return true;

      for (const [dr, dc] of deltas) {
        const nr = r + dr;
        const nc = c + dc;
        if (
          nr >= 0 &&
          nr < rows &&
          nc >= 0 &&
          nc < cols &&
          !visited.has(`${nr},${nc}`) &&
          board[nr][nc] === player
        ) {
          visited.add(`${nr},${nc}`);
          queue.push([nr, nc]);
        }
      }
    }

    return false;
  }
}
```