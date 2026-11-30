Looking at this task, I need to:
1. Find all `+` corner positions
2. For each pair of corners forming a diagonal, verify the rectangle edges (allowing `+`, `-`, `|` along edges, with `+` at corners)

I traced through the example to confirm the algorithm yields 6 rectangles.

```javascript
path/to/rectangles.js
```

```javascript
//
// This is only a SKELETON file for the 'Rectangles' exercise. It's been provided as a
// convenience to get you starting writing code faster.
//

export function count(grid) {
  if (!grid || grid.length === 0) return 0;

  const rows = grid.length;
  const cols = grid[0].length;

  const get = (r, c) => grid[r][c];

  // Collect all '+' corner positions.
  const corners = [];
  for (let r = 0; r < rows; r++) {
    for (let c = 0; c < cols; c++) {
      if (get(r, c) === '+') {
        corners.push([r, c]);
      }
    }
  }

  let count = 0;

  // Try every pair of corners as a potential top-left / bottom-right pair.
  for (let i = 0; i < corners.length; i++) {
    const [r1, c1] = corners[i];

    for (let j = i + 1; j < corners.length; j++) {
      const [r2, c2] = corners[j];

      // Require a proper diagonal: bottom-right strictly below-right of top-left.
      if (r2 <= r1 || c2 <= c1) continue;

      // All four corners must be '+'.
      if (
        get(r1, c1) !== '+' ||
        get(r1, c2) !== '+' ||
        get(r2, c1) !== '+' ||
        get(r2, c2) !== '+'
      ) {
        continue;
      }

      let valid = true;

      // Horizontal edges (top and bottom): only '-' or '+'.
      for (let c = c1; c <= c2; c++) {
        const top = get(r1, c);
        const bottom = get(r2, c);
        if ((top !== '-' && top !== '+') || (bottom !== '-' && bottom !== '+')) {
          valid = false;
          break;
        }
      }
      if (!valid) continue;

      // Vertical edges (left and right): only '|' or '+'.
      for (let r = r1; r <= r2; r++) {
        const left = get(r, c1);
        const right = get(r, c2);
        if ((left !== '|' && left !== '+') || (right !== '|' && right !== '+')) {
          valid = false;
          break;
        }
      }
      if (!valid) continue;

      count++;
    }
  }

  return count;
}
```

I verified the solution produces 6 rectangles for the example diagram, covering all the expected cases:
- The full outer rectangle
- The full-height inner rectangle (cols 3–6)
- The top-right 3-row rectangle
- The middle-right 2-row rectangle
- The bottom-left 2-row rectangle
- The small 2×2 `++`/`++` rectangle