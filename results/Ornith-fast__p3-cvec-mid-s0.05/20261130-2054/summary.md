# Results: Ornith-fast__p3-cvec-mid-s0.05

- Date: 2026-11-30 20:54
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20; later flags win) + overrides: -ctk f16 -ctv f16 --reasoning-budget 12000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now. --control-vector-scaled results/phase3/vectors/deliver-mean-all.gguf:0.05 --control-vector-layer-range 10 25

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| c | 2 | 1 | 1 |
| frontend | 5 | 3 | 4 |
| javascript | 2 | 0 | 0 |
| python | 3 | 0 | 0 |
| reasoning | 3 | 2 | 2 |
| rust | 2 | 0 | 0 |
| **Total** | **17** | **6 (35%)** | **7 (41%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| c-react | FAIL | 2 | 12293 | 363 |
| c-wordy | pass@1 | 1 | 3897 | 110 |
| frontend-data-table | FAIL | 2 | 19045 | 556 |
| frontend-navbar | pass@1 | 1 | 4572 | 128 |
| frontend-pricing-grid | pass@1 | 1 | 6659 | 186 |
| frontend-signup-form | pass@2 | 2 | 13607 | 393 |
| frontend-todo-app | pass@1 | 1 | 8201 | 230 |
| javascript-alphametics | FAIL | 2 | 14715 | 416 |
| javascript-zipper | FAIL | 2 | 5087 | 149 |
| python-forth | FAIL | 2 | 14385 | 409 |
| python-pov | FAIL | 2 | 4526 | 136 |
| python-sgf-parsing | FAIL | 2 | 15095 | 436 |
| reasoning-aime2025-i-05 | pass@1 | 1 | 4653 | 144 |
| reasoning-aime2025-i-08 | pass@1 | 1 | 2169 | 61 |
| reasoning-arc-0c786b71 | FAIL | 1 | 2982 | 85 |
| rust-decimal | FAIL | 2 | 18131 | 522 |
| rust-doubly-linked-list | FAIL | 2 | 12119 | 356 |
