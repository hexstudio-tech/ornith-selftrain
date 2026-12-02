## Analysis

Looking at the examples, each input is 3×4 and the output is 6×8.

**Step 1: Check the top-left 3×4 block against the input.**

For Example 1, input rotated 180°:
- Input: `[[6,2,4,2],[2,2,6,6],[6,4,2,4]]`
- Reversed rows, then reversed each row: `[[4,2,4,6],[6,6,2,2],[2,4,2,6]]`

The top-left block of the output is exactly `[[4,2,4,6],[6,6,2,2],[2,4,2,6]]` ✓

**Step 2: The rest is mirror symmetry.**
- Each row is horizontally mirrored (left half = right half reversed)
- The bottom 3 rows are the top 3 rows flipped vertically

Verified against Examples 2 and 3 as well — all match this rule.

## Applying to Test Input

Input:
```
8 5 7 8
7 7 8 8
5 5 8 5
```

**Rotate 180°** (reverse rows, then reverse each row):
```
5 8 5 5
8 8 7 7
8 7 5 8
```

**Mirror horizontally** (reverse each row for the right half):
- Row 0: `5 8 5 5` → `5 8 5 5 5 5 8 5`
- Row 1: `8 8 7 7` → `8 8 7 7 7 7 8 8`
- Row 2: `8 7 5 8` → `8 7 5 8 8 5 7 8`

**Mirror vertically** (repeat in reverse):
- Row 3 = Row 2
- Row 4 = Row 1
- Row 5 = Row 0

ANSWER: [[5, 8, 5, 5, 5, 5, 8, 5], [8, 8, 7, 7, 7, 7, 8, 8], [8, 7, 5, 8, 8, 5, 7, 8], [8, 7, 5, 8, 8, 5, 7, 8], [8, 8, 7, 7, 7, 7, 8, 8], [5, 8, 5, 5, 5, 5, 8, 5]]