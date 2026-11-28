# Results: Ornith-fast__budget12k

- Date: 2026-11-28 14:02
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20) + overrides: --reasoning-budget 12000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now.

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| c | 2 | 2 | 2 |
| frontend | 5 | 3 | 5 |
| javascript | 2 | 1 | 2 |
| python | 3 | 0 | 1 |
| reasoning | 3 | 3 | 3 |
| rust | 2 | 0 | 0 |
| **Total** | **17** | **9 (53%)** | **13 (76%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| c-react | pass@1 | 1 | 14454 | 407 |
| c-wordy | pass@1 | 1 | 12266 | 344 |
| frontend-data-table | pass@1 | 1 | 14844 | 424 |
| frontend-navbar | pass@1 | 1 | 13691 | 385 |
| frontend-pricing-grid | pass@2 | 2 | 22550 | 649 |
| frontend-signup-form | pass@2 | 2 | 27960 | 805 |
| frontend-todo-app | pass@1 | 1 | 15058 | 427 |
| javascript-alphametics | pass@2 | 2 | 27597 | 789 |
| javascript-zipper | pass@1 | 1 | 12973 | 367 |
| python-forth | FAIL | 2 | 26425 | 759 |
| python-pov | FAIL | 2 | 23840 | 682 |
| python-sgf-parsing | pass@2 | 2 | 18969 | 545 |
| reasoning-aime2025-i-05 | pass@1 | 1 | 10576 | 295 |
| reasoning-aime2025-i-08 | pass@1 | 1 | 3774 | 105 |
| reasoning-arc-0c786b71 | pass@1 | 1 | 4653 | 131 |
| rust-decimal | FAIL | 2 | 25833 | 777 |
| rust-doubly-linked-list | FAIL | 2 | 29756 | 874 |
