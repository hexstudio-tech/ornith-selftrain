# Results: Ornith-fast__p3dev-mid-s0.05

- Date: 2026-11-30 16:09
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20; later flags win) + overrides: -ctk f16 -ctv f16 --reasoning-budget 12000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now. --control-vector-scaled results/phase3/vectors/deliver-mean-all.gguf:0.05 --control-vector-layer-range 10 25

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| javascript | 4 | 1 | 2 |
| python | 4 | 0 | 2 |
| reasoning | 13 | 10 | 10 |
| **Total** | **21** | **11 (52%)** | **14 (67%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| javascript-ocr-numbers | pass@1 | 1 | 7470 | 209 |
| javascript-poker | FAIL | 2 | 7441 | 215 |
| javascript-rectangles | FAIL | 2 | 13462 | 383 |
| javascript-word-search | pass@2 | 2 | 1746 | 57 |
| python-book-store | pass@2 | 2 | 2377 | 75 |
| python-bowling | FAIL | 2 | 25312 | 718 |
| python-react | FAIL | 2 | 10433 | 296 |
| python-two-bucket | pass@2 | 2 | 13409 | 385 |
| reasoning-aime2022-i-05 | pass@1 | 1 | 3254 | 90 |
| reasoning-aime2022-i-08 | pass@1 | 1 | 13003 | 363 |
| reasoning-aime2022-ii-06 | pass@1 | 1 | 5190 | 144 |
| reasoning-aime2023-i-04 | FAIL | 1 | 3239 | 90 |
| reasoning-aime2023-i-07 | pass@1 | 1 | 6796 | 188 |
| reasoning-aime2023-ii-06 | FAIL | 1 | 11811 | 329 |
| reasoning-aime2024-i-04 | pass@1 | 1 | 829 | 24 |
| reasoning-aime2024-i-06 | pass@1 | 1 | 1791 | 50 |
| reasoning-aime2024-ii-05 | FAIL | 1 | 13111 | 366 |
| reasoning-math-counting-and-probability-015 | pass@1 | 1 | 405 | 12 |
| reasoning-math-counting-and-probability-019 | pass@1 | 1 | 6315 | 175 |
| reasoning-math-number-theory-001 | pass@1 | 1 | 1013 | 29 |
| reasoning-math-number-theory-002 | pass@1 | 1 | 844 | 24 |
