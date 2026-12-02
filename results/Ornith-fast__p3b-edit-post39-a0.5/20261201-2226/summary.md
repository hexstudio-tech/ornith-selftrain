# Results: Ornith-fast__p3b-edit-post39-a0.5

- Date: 2026-12-01 22:26
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20; later flags win) + overrides: -ctk f16 -ctv f16 --reasoning-budget 12000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now. --lora-scaled results/phase3b/adapters/top-post-L39.gguf:0.5

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| c | 2 | 1 | 1 |
| frontend | 5 | 2 | 5 |
| javascript | 2 | 1 | 1 |
| python | 3 | 1 | 2 |
| reasoning | 3 | 3 | 3 |
| rust | 2 | 0 | 0 |
| **Total** | **17** | **8 (47%)** | **12 (71%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| c-react | FAIL | 2 | 28051 | 1005 |
| c-wordy | pass@1 | 1 | 7425 | 250 |
| frontend-data-table | pass@1 | 1 | 14592 | 507 |
| frontend-navbar | pass@1 | 1 | 14026 | 477 |
| frontend-pricing-grid | pass@2 | 2 | 16273 | 587 |
| frontend-signup-form | pass@2 | 2 | 18350 | 655 |
| frontend-todo-app | pass@2 | 2 | 20095 | 719 |
| javascript-alphametics | FAIL | 2 | 26209 | 858 |
| javascript-zipper | pass@1 | 1 | 5472 | 178 |
| python-forth | FAIL | 2 | 26418 | 867 |
| python-pov | pass@2 | 2 | 7994 | 268 |
| python-sgf-parsing | pass@1 | 1 | 13157 | 430 |
| reasoning-aime2025-i-05 | pass@1 | 1 | 8359 | 268 |
| reasoning-aime2025-i-08 | pass@1 | 1 | 1928 | 63 |
| reasoning-arc-0c786b71 | pass@1 | 1 | 12819 | 416 |
| rust-decimal | FAIL | 2 | 18467 | 612 |
| rust-doubly-linked-list | FAIL | 2 | 32013 | 1108 |
