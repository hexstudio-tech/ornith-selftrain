path/rectangles.js
```javascript
//
// This is only a SKELETON file for the 'Rectangles' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

function isHorizontal(grid, row, c1, c2) {
  for (let c = c1; c <= c2; c++) {
    const ch = grid[row][c];
    if (ch !== '-' && ch !== '+') return false;
  }
  return true;
}

function isVertical(grid, col, r1, r2) {
  for (let r = r1; r <= r2; r++) {
    const ch = grid[r][col];
    if (ch !== '|' && ch !== '+') return false;
  }
  return true;
}

export function count(grid) {
  if (!grid || grid.length === 0) return 0;

  const rows = grid.length;
  const cols = grid[0].length;

  // Collect all corner positions.
  const corners = [];
  for (let r = 0; r < rows; r++) {
    for (let c = 0; c < cols; c++) {
      if (grid[r][c] === '+') {
        corners.push([r, c]);
      }
    }
  }

  let total = 0;

  // Try every pair of corners as the top-left and bottom-right diagonal.
  for (let i = 0; i < corners.length; i++) {
    const [r1, c1] = corners[i];
    for (let j = i + 1; j < corners.length; j++) {
      const [r2, c2] = corners[j];

      // Must form a proper diagonal (top-left vs bottom-right).
      if (r1 < r2 && c1 < c2) {
        // The other two corners must also be '+'.
        if (grid[r1][c2] === '+' && grid[r2][c1] === '+') {
          // All four edges must be valid.
          if (
            isHorizontal(grid, r1, c1, c2) &&
            isHorizontal(grid, r2, c1, c2) &&
            isVertical(grid, c1, r1, r2) &&
            isVertical(grid, c2, r1, r2)
          ) {
            total++;
          }
        }
      }
    }
  }

  return total;
}
```