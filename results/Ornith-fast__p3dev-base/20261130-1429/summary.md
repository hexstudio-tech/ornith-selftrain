# Results: Ornith-fast__p3dev-base

- Date: 2026-11-30 14:29
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20; later flags win) + overrides: -ctk f16 -ctv f16 --reasoning-budget 12000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now.

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| javascript | 4 | 1 | 1 |
| python | 4 | 1 | 2 |
| reasoning | 13 | 12 | 12 |
| **Total** | **21** | **14 (67%)** | **15 (71%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| javascript-ocr-numbers | FAIL | 2 | 25574 | 742 |
| javascript-poker | FAIL | 2 | 10285 | 300 |
| javascript-rectangles | pass@1 | 1 | 12610 | 352 |
| javascript-word-search | FAIL | 2 | 15162 | 432 |
| python-book-store | pass@2 | 2 | 13807 | 396 |
| python-bowling | FAIL | 2 | 26249 | 744 |
| python-react | FAIL | 2 | 13371 | 381 |
| python-two-bucket | pass@1 | 1 | 12969 | 364 |
| reasoning-aime2022-i-05 | pass@1 | 1 | 4066 | 113 |
| reasoning-aime2022-i-08 | pass@1 | 1 | 13206 | 369 |
| reasoning-aime2022-ii-06 | pass@1 | 1 | 7654 | 212 |
| reasoning-aime2023-i-04 | pass@1 | 1 | 5278 | 146 |
| reasoning-aime2023-i-07 | pass@1 | 1 | 6108 | 169 |
| reasoning-aime2023-ii-06 | pass@1 | 1 | 12976 | 362 |
| reasoning-aime2024-i-04 | pass@1 | 1 | 1456 | 41 |
| reasoning-aime2024-i-06 | pass@1 | 1 | 1379 | 39 |
| reasoning-aime2024-ii-05 | FAIL | 1 | 13332 | 372 |
| reasoning-math-counting-and-probability-015 | pass@1 | 1 | 437 | 13 |
| reasoning-math-counting-and-probability-019 | pass@1 | 1 | 12706 | 354 |
| reasoning-math-number-theory-001 | pass@1 | 1 | 1149 | 33 |
| reasoning-math-number-theory-002 | pass@1 | 1 | 1033 | 29 |
