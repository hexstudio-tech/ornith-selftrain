//
// This is only a SKELETON file for the 'Connect' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export class Board {
  constructor(boards) {
    this.grid = [];
    for (let r = 0; r < boards.length; r++) {
      // Each row is indented; split on spaces and drop the empty tokens.
      const cells = boards[r].split(' ').filter((c) => c !== '');
      this.grid.push(cells);
    }
    this.rows = this.grid.length;
    this.cols = this.grid.length ? this.grid[0].length : 0;
  }

  winner() {
    if (this._connects('O')) return 'O';
    if (this._connects('X')) return 'X';
    return '';
  }

  _connects(player) {
    const queue = [];
    const visited = new Set();

    // O starts on the top row (row 0), X starts on the left column (col 0).
    for (let r = 0; r < this.rows; r++) {
      for (let c = 0; c < this.cols; c++) {
        if (this.grid[r][c] === player) {
          const start =
            player === 'O' ? r === 0 : c === 0;
          if (start) {
            queue.push([r, c]);
            visited.add(r + ',' + c);
          }
        }
      }
    }

    while (queue.length > 0) {
      const [r, c] = queue.shift();

      // O wins by reaching the bottom row, X wins by reaching the right column.
      if (player === 'O' && r === this.rows - 1) return true;
      if (player === 'X' && c === this.cols - 1) return true;

      for (const [dr, dc] of Board.DIRECTIONS) {
        const nr = r + dr;
        const nc = c + dc;
        if (
          nr >= 0 &&
          nr < this.rows &&
          nc >= 0 &&
          nc < this.cols &&
          this.grid[nr][nc] === player &&
          !visited.has(nr + ',' + nc)
        ) {
          visited.add(nr + ',' + nc);
          queue.push([nr, nc]);
        }
      }
    }

    return false;
  }
}

// Symmetric hexagonal adjacency for the offset (parallelogram) board.
Board.DIRECTIONS = [
  [0, -1], [0, 1],
  [1, -1], [1, 0],
  [-1, 1], [-1, 0],
];
