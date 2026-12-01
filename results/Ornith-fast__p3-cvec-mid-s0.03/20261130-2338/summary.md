# Results: Ornith-fast__p3-cvec-mid-s0.03

- Date: 2026-11-30 23:38
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20; later flags win) + overrides: -ctk f16 -ctv f16 --reasoning-budget 12000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now. --control-vector-scaled results/phase3/vectors/deliver-mean-all.gguf:0.03 --control-vector-layer-range 10 25

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| c | 2 | 0 | 0 |
| frontend | 5 | 2 | 4 |
| javascript | 2 | 1 | 1 |
| python | 3 | 0 | 0 |
| reasoning | 3 | 3 | 3 |
| rust | 2 | 0 | 0 |
| **Total** | **17** | **6 (35%)** | **8 (47%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| c-react | FAIL | 2 | 22172 | 635 |
| c-wordy | FAIL | 2 | 18125 | 512 |
| frontend-data-table | pass@2 | 2 | 18413 | 537 |
| frontend-navbar | pass@1 | 1 | 5427 | 152 |
| frontend-pricing-grid | pass@1 | 1 | 8525 | 239 |
| frontend-signup-form | pass@2 | 2 | 9944 | 293 |
| frontend-todo-app | FAIL | 2 | 24439 | 708 |
| javascript-alphametics | FAIL | 2 | 15839 | 448 |
| javascript-zipper | pass@1 | 1 | 2466 | 71 |
| python-forth | FAIL | 2 | 25538 | 726 |
| python-pov | FAIL | 2 | 13870 | 399 |
| python-sgf-parsing | FAIL | 2 | 26401 | 756 |
| reasoning-aime2025-i-05 | pass@1 | 1 | 6560 | 182 |
| reasoning-aime2025-i-08 | pass@1 | 1 | 1765 | 50 |
| reasoning-arc-0c786b71 | pass@1 | 1 | 5506 | 155 |
| rust-decimal | FAIL | 2 | 19831 | 573 |
| rust-doubly-linked-list | FAIL | 2 | 17980 | 527 |
