# Results: Ornith-fast__p3-cvec-mid-s0.015

- Date: 2026-12-01 10:18
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20; later flags win) + overrides: -ctk f16 -ctv f16 --reasoning-budget 12000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now. --control-vector-scaled results/phase3/vectors/deliver-mean-all.gguf:0.015 --control-vector-layer-range 10 25

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| c | 2 | 1 | 2 |
| frontend | 5 | 2 | 5 |
| javascript | 2 | 1 | 1 |
| python | 3 | 1 | 2 |
| reasoning | 3 | 3 | 3 |
| rust | 2 | 0 | 0 |
| **Total** | **17** | **8 (47%)** | **13 (76%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| c-react | pass@2 | 2 | 17712 | 503 |
| c-wordy | pass@1 | 1 | 10847 | 302 |
| frontend-data-table | pass@2 | 2 | 21552 | 626 |
| frontend-navbar | pass@1 | 1 | 7066 | 196 |
| frontend-pricing-grid | pass@1 | 1 | 12167 | 340 |
| frontend-signup-form | pass@2 | 2 | 19259 | 552 |
| frontend-todo-app | pass@2 | 2 | 22469 | 648 |
| javascript-alphametics | FAIL | 2 | 19561 | 556 |
| javascript-zipper | pass@1 | 1 | 2655 | 76 |
| python-forth | FAIL | 2 | 20980 | 597 |
| python-pov | pass@2 | 2 | 6500 | 188 |
| python-sgf-parsing | pass@1 | 1 | 13220 | 374 |
| reasoning-aime2025-i-05 | pass@1 | 1 | 8023 | 223 |
| reasoning-aime2025-i-08 | pass@1 | 1 | 2523 | 70 |
| reasoning-arc-0c786b71 | pass@1 | 1 | 5215 | 146 |
| rust-decimal | FAIL | 2 | 18741 | 540 |
| rust-doubly-linked-list | FAIL | 2 | 18532 | 542 |
