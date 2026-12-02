# Results: Ornith-fast__p3b-edit-post39-a1

- Date: 2026-12-02 01:01
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20; later flags win) + overrides: -ctk f16 -ctv f16 --reasoning-budget 12000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now. --lora-scaled results/phase3b/adapters/top-post-L39.gguf:1

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| c | 2 | 0 | 0 |
| frontend | 5 | 4 | 5 |
| javascript | 2 | 1 | 2 |
| python | 3 | 0 | 1 |
| reasoning | 3 | 3 | 3 |
| rust | 2 | 0 | 0 |
| **Total** | **17** | **8 (47%)** | **11 (65%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| c-react | FAIL | 2 | 27741 | 913 |
| c-wordy | FAIL | 2 | 25911 | 846 |
| frontend-data-table | pass@1 | 1 | 14907 | 488 |
| frontend-navbar | pass@1 | 1 | 14267 | 462 |
| frontend-pricing-grid | pass@1 | 1 | 14227 | 461 |
| frontend-signup-form | pass@2 | 2 | 28285 | 933 |
| frontend-todo-app | pass@1 | 1 | 15321 | 498 |
| javascript-alphametics | pass@2 | 2 | 14721 | 483 |
| javascript-zipper | pass@1 | 1 | 3652 | 120 |
| python-forth | FAIL | 2 | 19469 | 637 |
| python-pov | pass@2 | 2 | 9580 | 318 |
| python-sgf-parsing | FAIL | 2 | 26372 | 870 |
| reasoning-aime2025-i-05 | pass@1 | 1 | 6281 | 202 |
| reasoning-aime2025-i-08 | pass@1 | 1 | 2117 | 69 |
| reasoning-arc-0c786b71 | pass@1 | 1 | 8204 | 266 |
| rust-decimal | FAIL | 2 | 20312 | 683 |
| rust-doubly-linked-list | FAIL | 2 | 20436 | 686 |
