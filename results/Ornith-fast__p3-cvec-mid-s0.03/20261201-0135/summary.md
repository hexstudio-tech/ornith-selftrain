# Results: Ornith-fast__p3-cvec-mid-s0.03

- Date: 2026-12-01 01:35
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20; later flags win) + overrides: -ctk f16 -ctv f16 --reasoning-budget 12000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now. --control-vector-scaled results/phase3/vectors/deliver-mean-all.gguf:0.03 --control-vector-layer-range 10 25

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| c | 2 | 0 | 0 |
| frontend | 5 | 4 | 5 |
| javascript | 2 | 1 | 1 |
| python | 3 | 0 | 0 |
| reasoning | 3 | 3 | 3 |
| rust | 2 | 0 | 0 |
| **Total** | **17** | **8 (47%)** | **9 (53%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| c-react | FAIL | 2 | 24807 | 706 |
| c-wordy | FAIL | 2 | 13364 | 381 |
| frontend-data-table | pass@2 | 2 | 16185 | 474 |
| frontend-navbar | pass@1 | 1 | 7471 | 208 |
| frontend-pricing-grid | pass@1 | 1 | 7299 | 204 |
| frontend-signup-form | pass@1 | 1 | 8559 | 240 |
| frontend-todo-app | pass@1 | 1 | 12801 | 360 |
| javascript-alphametics | FAIL | 2 | 4915 | 145 |
| javascript-zipper | pass@1 | 1 | 1952 | 57 |
| python-forth | FAIL | 2 | 25828 | 732 |
| python-pov | FAIL | 2 | 9206 | 266 |
| python-sgf-parsing | FAIL | 2 | 16826 | 484 |
| reasoning-aime2025-i-05 | pass@1 | 1 | 6547 | 182 |
| reasoning-aime2025-i-08 | pass@1 | 1 | 2003 | 56 |
| reasoning-arc-0c786b71 | pass@1 | 1 | 3783 | 107 |
| rust-decimal | FAIL | 2 | 18056 | 519 |
| rust-doubly-linked-list | FAIL | 2 | 15469 | 456 |
