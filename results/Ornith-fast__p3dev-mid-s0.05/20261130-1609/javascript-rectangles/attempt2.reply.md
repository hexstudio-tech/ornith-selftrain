The tests pass an array of strings rather than a single string. I need to handle that input format.

path/rectangles.js
```javascript
//
// This is only a SKELETON file for the 'Rectangles' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export function count(text) {
  // Accept either an array of lines or a single newline-separated string.
  const grid = Array.isArray(text) ? text : (text || '').split('\n');
  const rows = grid.length;
  if (rows === 0) return 0;
  const cols = grid[0].length;

  const charAt = (r, c) => grid[r][c];

  const isCorner = (r, c) => charAt(r, c) === '+';
  const isHorizontal = (r, c) => charAt(r, c) === '-';
  const isVertical = (r, c) => charAt(r, c) === '|';

  let count = 0;

  for (let r1 = 0; r1 < rows; r1++) {
    for (let c1 = 0; c1 < cols; c1++) {
      if (!isCorner(r1, c1)) continue;

      for (let c2 = c1 + 1; c2 < cols; c2++) {
        // Top edge must be horizontal between the two top corners.
        let topOk = true;
        for (let c = c1 + 1; c < c2; c++) {
          if (!isHorizontal(r1, c)) { topOk = false; break; }
        }
        if (!topOk) continue;

        if (!isCorner(r1, c2)) continue;

        for (let r2 = r1 + 1; r2 < rows; r2++) {
          // Bottom edge must be horizontal between the two bottom corners.
          let bottomOk = true;
          for (let c = c1 + 1; c < c2; c++) {
            if (!isHorizontal(r2, c)) { bottomOk = false; break; }
          }
          if (!bottomOk) continue;

          if (!isCorner(r2, c1) || !isCorner(r2, c2)) continue;

          // Left edge must be vertical.
          let leftOk = true;
          for (let r = r1 + 1; r < r2; r++) {
            if (!isVertical(r, c1)) { leftOk = false; break; }
          }
          if (!leftOk) continue;

          // Right edge must be vertical.
          let rightOk = true;
          for (let r = r1 + 1; r < r2; r++) {
            if (!isVertical(r, c2)) { rightOk = false; break; }
          }
          if (!rightOk) continue;

          count++;
        }
      }
    }
  }

  return count;
}
```