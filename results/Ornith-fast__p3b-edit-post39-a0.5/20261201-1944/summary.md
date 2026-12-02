# Results: Ornith-fast__p3b-edit-post39-a0.5

- Date: 2026-12-01 19:44
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20; later flags win) + overrides: -ctk f16 -ctv f16 --reasoning-budget 12000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now. --lora-scaled results/phase3b/adapters/top-post-L39.gguf:0.5

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| c | 2 | 0 | 2 |
| frontend | 5 | 3 | 5 |
| javascript | 2 | 0 | 2 |
| python | 3 | 0 | 0 |
| reasoning | 3 | 3 | 3 |
| rust | 2 | 0 | 0 |
| **Total** | **17** | **6 (35%)** | **12 (71%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| c-react | pass@2 | 2 | 16436 | 544 |
| c-wordy | pass@2 | 2 | 26621 | 868 |
| frontend-data-table | pass@1 | 1 | 14692 | 481 |
| frontend-navbar | pass@2 | 2 | 21497 | 706 |
| frontend-pricing-grid | pass@1 | 1 | 14513 | 471 |
| frontend-signup-form | pass@1 | 1 | 10959 | 356 |
| frontend-todo-app | pass@2 | 2 | 29186 | 966 |
| javascript-alphametics | pass@2 | 2 | 16610 | 545 |
| javascript-zipper | pass@2 | 2 | 16029 | 524 |
| python-forth | FAIL | 2 | 19018 | 620 |
| python-pov | FAIL | 2 | 16839 | 554 |
| python-sgf-parsing | FAIL | 2 | 27802 | 921 |
| reasoning-aime2025-i-05 | pass@1 | 1 | 10071 | 324 |
| reasoning-aime2025-i-08 | pass@1 | 1 | 5918 | 191 |
| reasoning-arc-0c786b71 | pass@1 | 1 | 3710 | 122 |
| rust-decimal | FAIL | 2 | 22863 | 758 |
| rust-doubly-linked-list | FAIL | 2 | 21593 | 742 |
