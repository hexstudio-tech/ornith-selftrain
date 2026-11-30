# Results: Ornith-fast__p3dev-all-s0.04

- Date: 2026-11-30 18:26
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20; later flags win) + overrides: -ctk f16 -ctv f16 --reasoning-budget 12000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now. --control-vector-scaled results/phase3/vectors/deliver-mean-all.gguf:0.04 --control-vector-layer-range 1 39

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| javascript | 4 | 2 | 2 |
| python | 4 | 0 | 1 |
| reasoning | 13 | 10 | 10 |
| **Total** | **21** | **12 (57%)** | **13 (62%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| javascript-ocr-numbers | FAIL | 2 | 19094 | 543 |
| javascript-poker | pass@1 | 1 | 3075 | 86 |
| javascript-rectangles | pass@1 | 1 | 8453 | 235 |
| javascript-word-search | FAIL | 2 | 2259 | 72 |
| python-book-store | FAIL | 2 | 1979 | 64 |
| python-bowling | FAIL | 2 | 7838 | 228 |
| python-react | FAIL | 2 | 3208 | 95 |
| python-two-bucket | pass@2 | 2 | 13534 | 389 |
| reasoning-aime2022-i-05 | pass@1 | 1 | 2593 | 72 |
| reasoning-aime2022-i-08 | FAIL | 1 | 12872 | 360 |
| reasoning-aime2022-ii-06 | pass@1 | 1 | 7344 | 204 |
| reasoning-aime2023-i-04 | pass@1 | 1 | 3140 | 87 |
| reasoning-aime2023-i-07 | FAIL | 1 | 4635 | 129 |
| reasoning-aime2023-ii-06 | pass@1 | 1 | 13039 | 365 |
| reasoning-aime2024-i-04 | pass@1 | 1 | 612 | 18 |
| reasoning-aime2024-i-06 | pass@1 | 1 | 926 | 26 |
| reasoning-aime2024-ii-05 | FAIL | 1 | 12873 | 360 |
| reasoning-math-counting-and-probability-015 | pass@1 | 1 | 414 | 12 |
| reasoning-math-counting-and-probability-019 | pass@1 | 1 | 12730 | 356 |
| reasoning-math-number-theory-001 | pass@1 | 1 | 1001 | 29 |
| reasoning-math-number-theory-002 | pass@1 | 1 | 1259 | 36 |
