# Results: Ornith-fast__p3dev-mid-s0.07

- Date: 2026-11-30 17:19
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20; later flags win) + overrides: -ctk f16 -ctv f16 --reasoning-budget 12000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now. --control-vector-scaled results/phase3/vectors/deliver-mean-all.gguf:0.07 --control-vector-layer-range 10 25

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| javascript | 4 | 0 | 1 |
| python | 4 | 0 | 2 |
| reasoning | 13 | 10 | 10 |
| **Total** | **21** | **10 (48%)** | **13 (62%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| javascript-ocr-numbers | pass@2 | 2 | 20188 | 578 |
| javascript-poker | FAIL | 2 | 6353 | 192 |
| javascript-rectangles | FAIL | 2 | 5910 | 176 |
| javascript-word-search | FAIL | 2 | 1681 | 56 |
| python-book-store | pass@2 | 2 | 2232 | 73 |
| python-bowling | FAIL | 2 | 14869 | 436 |
| python-react | FAIL | 2 | 2777 | 90 |
| python-two-bucket | pass@2 | 2 | 13678 | 399 |
| reasoning-aime2022-i-05 | pass@1 | 1 | 3953 | 110 |
| reasoning-aime2022-i-08 | pass@1 | 1 | 10864 | 304 |
| reasoning-aime2022-ii-06 | pass@1 | 1 | 12910 | 361 |
| reasoning-aime2023-i-04 | pass@1 | 1 | 2973 | 83 |
| reasoning-aime2023-i-07 | pass@1 | 1 | 5352 | 148 |
| reasoning-aime2023-ii-06 | FAIL | 1 | 12816 | 358 |
| reasoning-aime2024-i-04 | pass@1 | 1 | 750 | 22 |
| reasoning-aime2024-i-06 | pass@1 | 1 | 1084 | 31 |
| reasoning-aime2024-ii-05 | FAIL | 1 | 12702 | 355 |
| reasoning-math-counting-and-probability-015 | pass@1 | 1 | 379 | 12 |
| reasoning-math-counting-and-probability-019 | FAIL | 1 | 5086 | 142 |
| reasoning-math-number-theory-001 | pass@1 | 1 | 1073 | 30 |
| reasoning-math-number-theory-002 | pass@1 | 1 | 1223 | 34 |
