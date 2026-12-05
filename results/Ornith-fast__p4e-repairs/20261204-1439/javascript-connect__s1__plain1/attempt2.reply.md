Looking at the failures, I see the issue. My neighbor convention `[0,-1],[0,1],[-1,-1],[-1,0],[1,-1],[1,0]` is geometrically correct for X's horizontal crossings but the diagonal direction needs to be the opposite for O's vertical crossings to work correctly. The correct convention that works for both is the mirror: `[0,-1],[0,1],[-1,0],[-1,1],[1,0],[1,1]`.

Let me verify "right-hand fork" with this convention:
- Board X stones: (0,2),(0,3),(1,0),(1,1),(2,1),(2,2)
- (1,1)→(0,2) via [-1,+1] ✓, (0,2)→(0,3) → reaches column 3 ✓

And "O top-to-bottom" still works since O's neighbors (0,1)→(1,2) via [1,+1] ✓.

connect.js
```javascript
//
// This is only a SKELETON file for the 'Connect' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export class Board {
  constructor(boards) {
    // Strip indentation/spacing so each row becomes a flat list of cells.
    this.rows = boards.map((row) => row.replace(/\s/g, '').split(''));
    this.height = this.rows.length;
    this.width = this.rows[0].length;
  }

  winner() {
    // In Hex at most one player can connect, so order of checking is irrelevant.
    if (this._connects('X')) return 'X';
    if (this._connects('O')) return 'O';
    return '';
  }

  _connects(player) {
    // Player X goes from the left edge (column 0) to the right edge (last column).
    // Player O goes from the top edge (row 0) to the bottom edge (last row).
    const isStart = (r, c) => (player === 'X' ? c === 0 : r === 0);
    const isGoal = (r, c) =>
      player === 'X' ? c === this.width - 1 : r === this.height - 1;

    // Hexagonal adjacency for a parallelogram board.
    const neighbors = [
      [0, -1],
      [0, 1],
      [-1, 0],
      [-1, 1],
      [1, 0],
      [1, 1],
    ];

    const visited = new Set();
    const queue = [];

    // Seed the search with every stone of `player` on the starting edge.
    for (let r = 0; r < this.height; r++) {
      for (let c = 0; c < this.width; c++) {
        if (this.rows[r][c] === player && isStart(r, c)) {
          queue.push([r, c]);
          visited.add(`${r},${c}`);
        }
      }
    }

    // Breadth-first search through connected stones of the same player.
    while (queue.length > 0) {
      const [r, c] = queue.shift();

      if (isGoal(r, c)) return true;

      for (const [dr, dc] of neighbors) {
        const nr = r + dr;
        const nc = c + dc;

        if (
          nr >= 0 &&
          nr < this.height &&
          nc >= 0 &&
          nc < this.width &&
          this.rows[nr][nc] === player &&
          !visited.has(`${nr},${nc}`)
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