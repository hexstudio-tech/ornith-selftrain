# Results: Ornith-fast__p3dev-mid-s0.05

- Date: 2026-12-01 04:36
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20; later flags win) + overrides: -ctk f16 -ctv f16 --reasoning-budget 12000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now. --control-vector-scaled results/phase3/vectors/deliver-mean-all.gguf:0.05 --control-vector-layer-range 10 25

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| javascript | 4 | 1 | 1 |
| python | 4 | 0 | 0 |
| reasoning | 13 | 12 | 12 |
| **Total** | **21** | **13 (62%)** | **13 (62%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| javascript-ocr-numbers | FAIL | 2 | 20246 | 575 |
| javascript-poker | FAIL | 2 | 8309 | 240 |
| javascript-rectangles | pass@1 | 1 | 12103 | 338 |
| javascript-word-search | FAIL | 2 | 2045 | 66 |
| python-book-store | FAIL | 2 | 3290 | 100 |
| python-bowling | FAIL | 2 | 5257 | 156 |
| python-react | FAIL | 2 | 10269 | 291 |
| python-two-bucket | FAIL | 2 | 15736 | 445 |
| reasoning-aime2022-i-05 | pass@1 | 1 | 2774 | 77 |
| reasoning-aime2022-i-08 | pass@1 | 1 | 13045 | 364 |
| reasoning-aime2022-ii-06 | pass@1 | 1 | 4007 | 111 |
| reasoning-aime2023-i-04 | pass@1 | 1 | 3606 | 100 |
| reasoning-aime2023-i-07 | pass@1 | 1 | 5277 | 146 |
| reasoning-aime2023-ii-06 | pass@1 | 1 | 11653 | 325 |
| reasoning-aime2024-i-04 | pass@1 | 1 | 826 | 24 |
| reasoning-aime2024-i-06 | pass@1 | 1 | 1410 | 40 |
| reasoning-aime2024-ii-05 | FAIL | 1 | 12678 | 354 |
| reasoning-math-counting-and-probability-015 | pass@1 | 1 | 448 | 13 |
| reasoning-math-counting-and-probability-019 | pass@1 | 1 | 8631 | 240 |
| reasoning-math-number-theory-001 | pass@1 | 1 | 881 | 25 |
| reasoning-math-number-theory-002 | pass@1 | 1 | 1427 | 40 |
