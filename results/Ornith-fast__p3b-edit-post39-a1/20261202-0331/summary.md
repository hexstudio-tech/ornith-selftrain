# Results: Ornith-fast__p3b-edit-post39-a1

- Date: 2026-12-02 03:31
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20; later flags win) + overrides: -ctk f16 -ctv f16 --reasoning-budget 12000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now. --lora-scaled results/phase3b/adapters/top-post-L39.gguf:1

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| c | 2 | 1 | 1 |
| frontend | 5 | 5 | 5 |
| javascript | 2 | 1 | 1 |
| python | 3 | 0 | 2 |
| reasoning | 3 | 3 | 3 |
| rust | 2 | 0 | 0 |
| **Total** | **17** | **10 (59%)** | **12 (71%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| c-react | FAIL | 2 | 17722 | 588 |
| c-wordy | pass@1 | 1 | 12444 | 403 |
| frontend-data-table | pass@1 | 1 | 14844 | 486 |
| frontend-navbar | pass@1 | 1 | 13506 | 437 |
| frontend-pricing-grid | pass@1 | 1 | 13883 | 451 |
| frontend-signup-form | pass@1 | 1 | 13762 | 446 |
| frontend-todo-app | pass@1 | 1 | 14844 | 482 |
| javascript-alphametics | FAIL | 2 | 26709 | 874 |
| javascript-zipper | pass@1 | 1 | 3511 | 116 |
| python-forth | pass@2 | 2 | 26671 | 876 |
| python-pov | FAIL | 2 | 19921 | 654 |
| python-sgf-parsing | pass@2 | 2 | 15649 | 518 |
| reasoning-aime2025-i-05 | pass@1 | 1 | 8707 | 280 |
| reasoning-aime2025-i-08 | pass@1 | 1 | 2372 | 77 |
| reasoning-arc-0c786b71 | pass@1 | 1 | 5557 | 180 |
| rust-decimal | FAIL | 2 | 29770 | 984 |
| rust-doubly-linked-list | FAIL | 2 | 30829 | 1032 |
