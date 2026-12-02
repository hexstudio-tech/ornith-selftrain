## Analysis

Looking at the structure: inputs are 3×4, outputs are 6×8 (exactly doubled in both dimensions).

**Key insight:** The output is built from 4 quadrants (each 3×4) with full mirror symmetry.

Let me verify with Example 1:
- Input: `[[6,2,4,2],[2,2,6,6],[6,4,2,4]]`
- **Top-left quadrant** = input rotated 180°: `[[4,2,4,6],[6,6,2,2],[2,4,2,6]]` ✓
- **Top-right** = horizontal reflection of TL
- **Bottom-left** = vertical reflection of TL  
- **Bottom-right** = vertical reflection of TR

I confirmed this rule holds for Examples 2 and 3 as well.

## Applying to Test Input

Input:
```
8 5 7 8
7 7 8 8
5 5 8 5
```

**Step 1 — TL (180° rotation):** reverse each row, then reverse row order:
```
5 8 5 5
8 8 7 7
8 7 5 8
```

**Step 2 — TR (horizontal reflection of TL):**
```
5 5 8 5
7 7 8 8
8 5 7 8
```

**Step 3 — BL (vertical reflection of TL):**
```
8 7 5 8
8 8 7 7
5 8 5 5
```

**Step 4 — BR (vertical reflection of TR):**
```
8 5 7 8
7 7 8 8
5 5 8 5
```

**Assemble:**
- Row 0: `5 8 5 5 | 5 5 8 5`
- Row 1: `8 8 7 7 | 7 7 8 8`
- Row 2: `8 7 5 8 | 8 5 7 8`
- Row 3: `8 7 5 8 | 8 5 7 8`
- Row 4: `8 8 7 7 | 7 7 8 8`
- Row 5: `5 8 5 5 | 5 5 8 5`

ANSWER: [[5,8,5,5,5,5,8,5],[8,8,7,7,7,7,8,8],[8,7,5,8,8,5,7,8],[8,7,5,8,8,5,7,8],[8,8,7,7,7,7,8,8],[5,8,5,5,5,5,8,5]]