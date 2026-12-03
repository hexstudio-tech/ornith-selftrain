# Results: Ornith-fast__p4s-exam-9k-a

- Date: 2026-12-02 18:29
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20; later flags win) + overrides: -ncmoe 40 -ctk f16 -ctv f16 --reasoning-budget 9000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now.

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| bash | 1 | 0 | 0 |
| c | 2 | 1 | 2 |
| frontend | 5 | 3 | 5 |
| javascript | 2 | 1 | 1 |
| python | 3 | 0 | 0 |
| reasoning | 3 | 3 | 3 |
| rust | 2 | 0 | 1 |
| **Total** | **18** | **8 (44%)** | **12 (67%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| bash-prune-snapshots | FAIL | 2 | 24370 | 751 |
| c-react | pass@1 | 1 | 11238 | 332 |
| c-wordy | pass@2 | 2 | 11803 | 356 |
| frontend-data-table | pass@1 | 1 | 11329 | 341 |
| frontend-navbar | pass@1 | 1 | 10399 | 324 |
| frontend-pricing-grid | pass@1 | 1 | 10881 | 362 |
| frontend-signup-form | pass@2 | 2 | 21808 | 747 |
| frontend-todo-app | pass@2 | 2 | 22322 | 681 |
| javascript-alphametics | FAIL | 2 | 4729 | 145 |
| javascript-zipper | pass@1 | 1 | 3544 | 106 |
| python-forth | FAIL | 2 | 19945 | 597 |
| python-pov | FAIL | 2 | 19692 | 591 |
| python-sgf-parsing | FAIL | 2 | 20044 | 606 |
| reasoning-aime2025-i-05 | pass@1 | 1 | 9304 | 274 |
| reasoning-aime2025-i-08 | pass@1 | 1 | 2948 | 87 |
| reasoning-arc-0c786b71 | pass@1 | 1 | 5459 | 162 |
| rust-decimal | pass@2 | 2 | 18780 | 624 |
| rust-doubly-linked-list | FAIL | 2 | 36094 | 1170 |
