# Results: Ornith-fast__p3dev-base

- Date: 2026-12-01 03:09
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20; later flags win) + overrides: -ctk f16 -ctv f16 --reasoning-budget 12000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now.

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| javascript | 4 | 2 | 3 |
| python | 4 | 1 | 2 |
| reasoning | 13 | 11 | 11 |
| **Total** | **21** | **14 (67%)** | **16 (76%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| javascript-ocr-numbers | pass@1 | 1 | 12754 | 358 |
| javascript-poker | FAIL | 2 | 10117 | 292 |
| javascript-rectangles | pass@1 | 1 | 12846 | 359 |
| javascript-word-search | pass@2 | 2 | 3861 | 116 |
| python-book-store | pass@2 | 2 | 13252 | 380 |
| python-bowling | FAIL | 2 | 25834 | 733 |
| python-react | FAIL | 2 | 13514 | 385 |
| python-two-bucket | pass@1 | 1 | 12938 | 364 |
| reasoning-aime2022-i-05 | pass@1 | 1 | 3214 | 90 |
| reasoning-aime2022-i-08 | pass@1 | 1 | 13222 | 369 |
| reasoning-aime2022-ii-06 | pass@1 | 1 | 11925 | 332 |
| reasoning-aime2023-i-04 | pass@1 | 1 | 4067 | 113 |
| reasoning-aime2023-i-07 | FAIL | 1 | 5789 | 161 |
| reasoning-aime2023-ii-06 | pass@1 | 1 | 12998 | 363 |
| reasoning-aime2024-i-04 | pass@1 | 1 | 1576 | 45 |
| reasoning-aime2024-i-06 | pass@1 | 1 | 2175 | 60 |
| reasoning-aime2024-ii-05 | FAIL | 1 | 12731 | 355 |
| reasoning-math-counting-and-probability-015 | pass@1 | 1 | 398 | 12 |
| reasoning-math-counting-and-probability-019 | pass@1 | 1 | 9844 | 274 |
| reasoning-math-number-theory-001 | pass@1 | 1 | 1403 | 40 |
| reasoning-math-number-theory-002 | pass@1 | 1 | 975 | 28 |
