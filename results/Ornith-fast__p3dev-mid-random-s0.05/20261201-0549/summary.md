# Results: Ornith-fast__p3dev-mid-random-s0.05

- Date: 2026-12-01 05:49
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20; later flags win) + overrides: -ctk f16 -ctv f16 --reasoning-budget 12000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now. --control-vector-scaled results/phase3/vectors/random-0.gguf:0.05 --control-vector-layer-range 10 25

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| javascript | 4 | 2 | 3 |
| python | 4 | 0 | 3 |
| reasoning | 13 | 12 | 12 |
| **Total** | **21** | **14 (67%)** | **18 (86%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| javascript-ocr-numbers | pass@1 | 1 | 12704 | 356 |
| javascript-poker | pass@2 | 2 | 9055 | 262 |
| javascript-rectangles | pass@1 | 1 | 12591 | 352 |
| javascript-word-search | FAIL | 2 | 3210 | 98 |
| python-book-store | pass@2 | 2 | 14676 | 419 |
| python-bowling | FAIL | 2 | 15199 | 436 |
| python-react | pass@2 | 2 | 19740 | 556 |
| python-two-bucket | pass@2 | 2 | 13969 | 402 |
| reasoning-aime2022-i-05 | pass@1 | 1 | 3166 | 88 |
| reasoning-aime2022-i-08 | pass@1 | 1 | 13041 | 364 |
| reasoning-aime2022-ii-06 | pass@1 | 1 | 10926 | 304 |
| reasoning-aime2023-i-04 | pass@1 | 1 | 4414 | 122 |
| reasoning-aime2023-i-07 | pass@1 | 1 | 7706 | 214 |
| reasoning-aime2023-ii-06 | pass@1 | 1 | 11575 | 323 |
| reasoning-aime2024-i-04 | pass@1 | 1 | 1499 | 43 |
| reasoning-aime2024-i-06 | pass@1 | 1 | 1631 | 46 |
| reasoning-aime2024-ii-05 | FAIL | 1 | 13422 | 374 |
| reasoning-math-counting-and-probability-015 | pass@1 | 1 | 416 | 12 |
| reasoning-math-counting-and-probability-019 | pass@1 | 1 | 12706 | 355 |
| reasoning-math-number-theory-001 | pass@1 | 1 | 1307 | 37 |
| reasoning-math-number-theory-002 | pass@1 | 1 | 1038 | 29 |
