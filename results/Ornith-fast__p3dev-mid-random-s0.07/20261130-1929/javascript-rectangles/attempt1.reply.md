Looking at this problem, I need to:
1. Find all `+` positions in the grid
2. For each pair of positions that could be top-left and bottom-right corners, verify all four corners are `+` and all edges are valid (horizontal edges use `-`/`+`, vertical edges use `|`/`+`)

Let me verify my approach against the example (6 rectangles) mentally — all 6 rectangles have valid corners and edges, and my algorithm will find them.

```path/to/rectangles.js
//
// This is only a SKELETON file for the 'Rectangles' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export function count(grid) {
  if (!grid || grid.length === 0) return 0;

  const rows = grid.length;
  const cols = grid[0].length;

  // Collect all '+' positions
  const corners = [];
  for (let r = 0; r < rows; r++) {
    for (let c = 0; c < cols; c++) {
      if (grid[r][c] === '+') {
        corners.push([r, c]);
      }
    }
  }

  let total = 0;

  // Try every pair of corners as top-left and bottom-right
  for (let i = 0; i < corners.length; i++) {
    const [r1, c1] = corners[i];
    for (let j = i + 1; j < corners.length; j++) {
      const [r2, c2] = corners[j];

      // r2 must be below r1 and c2 must be right of c1
      if (r2 > r1 && c2 > c1) {
        if (
          grid[r1][c2] === '+' && // top-right
          grid[r2][c1] === '+' && // bottom-left
          grid[r2][c2] === '+' && // bottom-right
          hasValidEdges(grid, r1, c1, r2, c2)
        ) {
          total++;
        }
      }
    }
  }

  return total;
}

function hasValidEdges(grid, r1, c1, r2, c2) {
  // Horizontal edges (top row r1 and bottom row r2)
  for (let c = c1; c <= c2; c++) {
    if (!isHorizontal(grid[r1][c]) || !isHorizontal(grid[r2][c])) {
      return false;
    }
  }

  // Vertical edges (left column c1 and right column c2)
  for (let r = r1; r <= r2; r++) {
    if (!isVertical(grid[r][c1]) || !isVertical(grid[r][c2])) {
      return false;
    }
  }

  return true;
}

function isHorizontal(ch) {
  return ch === '-' || ch === '+';
}

function isVertical(ch) {
  return ch === '|' || ch === '+';
}
```