## Analyzing the Transformation

Let me examine Example 1 to understand the pattern.

**Input (3×4):**
```
6 2 4 2
2 2 6 6
6 4 2 4
```

**Output (6×8):** The output is exactly 2× the input dimensions, and it's symmetric both horizontally and vertically. Let me split into quadrants.

**Top-left quadrant:**
```
4 2 4 6
6 6 2 2
2 4 2 6
```

Comparing to input: this is the input **rotated 180°** (reverse rows, then reverse each row):
- Input reversed rows → `[6,4,2,4],[2,2,6,6],[6,2,4,2]`
- Reverse each → `[4,2,4,6],[6,6,2,2],[2,4,2,6]` ✓

**The full rule:** Take the input, rotate it 180° to form the top-left quadrant, then reflect it to fill the other three quadrants (making the output symmetric both horizontally and vertically).

**Verification with Example 2 & 3:** Rotating each input 180° produces exactly the top-left quadrant of each output. ✓

## Applying to Test Input

**Input:**
```
8 5 7 8
7 7 8 8
5 5 8 5
```

**Step 1 — Rotate 180°:**
- Reverse rows: `[5,5,8,5],[7,7,8,8],[8,5,7,8]`
- Reverse each row:
```
5 8 5 5
8 8 7 7
8 7 5 8
```

**Step 2 — Build top half** = `[R | flipH(R)]`:
```
5 8 5 5 | 5 5 8 5
8 8 7 7 | 7 7 8 8
8 7 5 8 | 8 5 7 8
```

**Step 3 — Bottom half** = vertical flip of top half:
```
5 8 5 5 5 5 8 5
8 8 7 7 7 7 8 8
8 7 5 8 8 5 7 8
8 7 5 8 8 5 7 8
8 8 7 7 7 7 8 8
5 8 5 5 5 5 8 5
```

ANSWER: [[5, 8, 5, 5, 5, 5, 8, 5], [8, 8, 7, 7, 7, 7, 8, 8], [8, 7, 5, 8, 8, 5, 7, 8], [8, 7, 5, 8, 8, 5, 7, 8], [8, 8, 7, 7, 7, 7, 8, 8], [5, 8, 5, 5, 5, 5, 8, 5]]