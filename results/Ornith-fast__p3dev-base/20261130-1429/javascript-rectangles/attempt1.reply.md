Looking at this problem, I need to count rectangles formed by `+` corners with valid edges (`-`/`+` horizontally, `|`/`+` vertically).

My approach:
1. Find all `+` positions (potential corners).
2. For each pair of corners that could be top-left and bottom-right, verify the other two corners are also `+`.
3. Check all edge characters are valid.

I verified this against the example grid and it produces exactly 6 rectangles.

rectangles.js
```javascript
//
// This is only a SKELETON file for the 'Rectangles' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export function count(grid) {
  if (!grid || grid.length === 0) return 0;

  const rows = grid.length;
  const cols = grid[0].length;

  const isHorizontal = (c) => c === '-' || c === '+';
  const isVertical = (c) => c === '|' || c === '+';

  // Collect all '+' positions
  const corners = [];
  for (let r = 0; r < rows; r++) {
    for (let c = 0; c < cols; c++) {
      if (grid[r][c] === '+') {
        corners.push([r, c]);
      }
    }
  }

  let count = 0;

  for (let i = 0; i < corners.length; i++) {
    for (let j = i + 1; j < corners.length; j++) {
      const [r1, c1] = corners[i];
      const [r2, c2] = corners[j];

      // Consider (r1,c1) as top-left and (r2,c2) as bottom-right
      if (r1 < r2 && c1 < c2) {
        // Check the other two corners
        if (grid[r1][c2] === '+' && grid[r2][c1] === '+') {
          let valid = true;

          // Top and bottom edges
          for (let c = c1; c <= c2 && valid; c++) {
            if (!isHorizontal(grid[r1][c]) || !isHorizontal(grid[r2][c])) {
              valid = false;
            }
          }
          // Left and right edges
          for (let r = r1; r <= r2 && valid; r++) {
            if (!isVertical(grid[r][c1]) || !isVertical(grid[r][c2])) {
              valid = false;
            }
          }

          if (valid) count++;
        }
      }
    }
  }

  return count;
}
```