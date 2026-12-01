# Results: Ornith-fast__p3-cvec-mid-s0.05

- Date: 2026-11-30 22:14
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20; later flags win) + overrides: -ctk f16 -ctv f16 --reasoning-budget 12000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now. --control-vector-scaled results/phase3/vectors/deliver-mean-all.gguf:0.05 --control-vector-layer-range 10 25

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| c | 2 | 0 | 1 |
| frontend | 5 | 4 | 4 |
| javascript | 2 | 1 | 2 |
| python | 3 | 0 | 0 |
| reasoning | 3 | 3 | 3 |
| rust | 2 | 0 | 0 |
| **Total** | **17** | **8 (47%)** | **10 (59%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| c-react | FAIL | 2 | 12605 | 360 |
| c-wordy | pass@2 | 2 | 7116 | 204 |
| frontend-data-table | pass@1 | 1 | 7869 | 224 |
| frontend-navbar | pass@1 | 1 | 5375 | 150 |
| frontend-pricing-grid | pass@1 | 1 | 9156 | 256 |
| frontend-signup-form | FAIL | 2 | 10059 | 295 |
| frontend-todo-app | pass@1 | 1 | 6921 | 194 |
| javascript-alphametics | pass@2 | 2 | 3710 | 112 |
| javascript-zipper | pass@1 | 1 | 1598 | 47 |
| python-forth | FAIL | 2 | 17319 | 493 |
| python-pov | FAIL | 2 | 17844 | 506 |
| python-sgf-parsing | FAIL | 2 | 14230 | 417 |
| reasoning-aime2025-i-05 | pass@1 | 1 | 6139 | 174 |
| reasoning-aime2025-i-08 | pass@1 | 1 | 2125 | 59 |
| reasoning-arc-0c786b71 | pass@1 | 1 | 6171 | 174 |
| rust-decimal | FAIL | 2 | 30127 | 862 |
| rust-doubly-linked-list | FAIL | 2 | 14385 | 420 |
