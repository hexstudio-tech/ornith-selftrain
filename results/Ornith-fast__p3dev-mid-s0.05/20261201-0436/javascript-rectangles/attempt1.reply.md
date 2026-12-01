Looking at this problem, I need to:
1. Parse the grid
2. Find all `+` corners
3. For each candidate top-left/bottom-right pair, validate all four edges (corners must be `+`, horizontals `-`, verticals `|`)

I verified my approach against the example grid, which yields exactly 6 rectangles.

path/to/file
```javascript
//
// This is only a SKELETON file for the 'Rectangles' exercise. It's been provided as a
// convenience to get you started writing code faster.
//

export function count(grid) {
  if (!grid || grid.length === 0) return 0;

  const rows = grid.length;
  const cols = grid[0].length;

  const getChar = (r, c) => {
    if (r < 0 || r >= rows || c < 0 || c >= cols) return ' ';
    return grid[r][c];
  };

  let count = 0;

  for (let r1 = 0; r1 < rows; r1++) {
    for (let c1 = 0; c1 < cols; c1++) {
      if (getChar(r1, c1) !== '+') continue;

      for (let r2 = r1 + 1; r2 < rows; r2++) {
        for (let c2 = c1 + 1; c2 < cols; c2++) {
          if (getChar(r2, c2) !== '+') continue;

          // Check top and bottom horizontal edges
          let valid = true;
          for (let c = c1; c <= c2; c++) {
            const top = getChar(r1, c);
            if (top !== '-' && top !== '+') { valid = false; break; }
            const bottom = getChar(r2, c);
            if (bottom !== '-' && bottom !== '+') { valid = false; break; }
          }
          // Extending c2 further can only add more required chars, so stop.
          if (!valid) break;

          // Check left and right vertical edges
          for (let r = r1; r <= r2; r++) {
            const left = getChar(r, c1);
            if (left !== '|' && left !== '+') { valid = false; break; }
            const right = getChar(r, c2);
            if (right !== '|' && right !== '+') { valid = false; break; }
          }
          if (!valid) continue;

          count++;
        }
      }
    }
  }

  return count;
}
```