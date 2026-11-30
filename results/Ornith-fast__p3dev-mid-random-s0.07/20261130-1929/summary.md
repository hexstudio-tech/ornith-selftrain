# Results: Ornith-fast__p3dev-mid-random-s0.07

- Date: 2026-11-30 19:29
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20; later flags win) + overrides: -ctk f16 -ctv f16 --reasoning-budget 12000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now. --control-vector-scaled results/phase3/vectors/random-0.gguf:0.07 --control-vector-layer-range 10 25

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| javascript | 4 | 2 | 2 |
| python | 4 | 0 | 3 |
| reasoning | 13 | 13 | 13 |
| **Total** | **21** | **15 (71%)** | **18 (86%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| javascript-ocr-numbers | pass@1 | 1 | 12728 | 358 |
| javascript-poker | FAIL | 2 | 6016 | 178 |
| javascript-rectangles | pass@1 | 1 | 3740 | 104 |
| javascript-word-search | FAIL | 2 | 2289 | 73 |
| python-book-store | pass@2 | 2 | 10174 | 294 |
| python-bowling | pass@2 | 2 | 26334 | 750 |
| python-react | pass@2 | 2 | 13492 | 383 |
| python-two-bucket | FAIL | 2 | 14213 | 410 |
| reasoning-aime2022-i-05 | pass@1 | 1 | 6354 | 176 |
| reasoning-aime2022-i-08 | pass@1 | 1 | 12926 | 362 |
| reasoning-aime2022-ii-06 | pass@1 | 1 | 11422 | 319 |
| reasoning-aime2023-i-04 | pass@1 | 1 | 3253 | 91 |
| reasoning-aime2023-i-07 | pass@1 | 1 | 7122 | 198 |
| reasoning-aime2023-ii-06 | pass@1 | 1 | 10983 | 306 |
| reasoning-aime2024-i-04 | pass@1 | 1 | 1386 | 39 |
| reasoning-aime2024-i-06 | pass@1 | 1 | 1460 | 41 |
| reasoning-aime2024-ii-05 | pass@1 | 1 | 12964 | 362 |
| reasoning-math-counting-and-probability-015 | pass@1 | 1 | 420 | 13 |
| reasoning-math-counting-and-probability-019 | pass@1 | 1 | 12737 | 363 |
| reasoning-math-number-theory-001 | pass@1 | 1 | 1317 | 38 |
| reasoning-math-number-theory-002 | pass@1 | 1 | 719 | 21 |
