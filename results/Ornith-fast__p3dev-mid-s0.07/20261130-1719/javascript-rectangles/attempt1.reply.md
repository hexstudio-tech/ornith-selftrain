## Approach

I'll implement a solution that:
1. Parses the grid into rows
2. Finds all `+` corner positions
3. For each pair of top-left/bottom-right corners, validates that all four edges consist of correct characters (`+` corners, `-` horizontal, `|` vertical)

```
rectangles.js
```

```javascript
//
// This is only a SKELETON file for the 'Rectangles' exercise. It's been provided as a
// convenience to get you writing code faster.
//

export function count(text) {
  if (!text) return 0;

  const lines = text.split('\n');
  const rows = lines.length;
  const cols = lines[0].length;

  const isCorner = (r, c) => lines[r][c] === '+';
  const isH = (r, c) => lines[r][c] === '-';
  const isV = (r, c) => lines[r][c] === '|';

  let total = 0;

  for (let r1 = 0; r1 < rows; r1++) {
    for (let c1 = 0; c1 < cols; c1++) {
      if (!isCorner(r1, c1)) continue;

      for (let c2 = c1 + 1; c2 < cols; c2++) {
        // Check top edge
        let topOk = true;
        for (let c = c1; c <= c2; c++) {
          if (c === c1 || c === c2) {
            if (!isCorner(r1, c)) { topOk = false; break; }
          } else {
            if (!isH(r1, c)) { topOk = false; break; }
          }
        }
        if (!topOk) continue;

        if (!isCorner(r1, c2)) continue;

        for (let r2 = r1 + 1; r2 < rows; r2++) {
          // Check bottom edge
          let botOk = true;
          for (let c = c1; c <= c2; c++) {
            if (c === c1 || c === c2) {
              if (!isCorner(r2, c)) { botOk = false; break; }
            } else {
              if (!isH(r2, c)) { botOk = false; break; }
          }
          if (!botOk) continue;

          // Check left edge
          let leftOk = true;
          for (let r = r1; r <= r2; r++) {
            if (r === r1 || r === r2) {
              if (!isCorner(r, c1)) { leftOk = false; break; }
            } else {
              if (!isV(r, c1)) { leftOk = false; break;
          }
          if (!leftOk) continue;

          // Check right edge
          let rightOk = true;
          for (let r = r1; r <= r2; r++) {
            if (r === r1 || r === r2) {
              if (!isCorner(r, c2)) { rightOk = false; break; }
            } else {
              if (!isV(r, c2)) { rightOk = false; break;
          }
          if (!rightOk) {
            total++;
          }
        }
      }
    }
  }

  return total;
}
```