# Results: Ornith-fast__budget12k-kvf16

- Date: 2026-11-28 21:09
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20) + overrides: --reasoning-budget 12000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now. -ctk f16 -ctv f16

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| c | 2 | 2 | 2 |
| frontend | 5 | 3 | 5 |
| javascript | 2 | 1 | 2 |
| python | 3 | 0 | 0 |
| reasoning | 3 | 3 | 3 |
| rust | 2 | 0 | 0 |
| **Total** | **17** | **9 (53%)** | **12 (71%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| c-react | pass@1 | 1 | 13548 | 376 |
| c-wordy | pass@1 | 1 | 12072 | 333 |
| frontend-data-table | pass@2 | 2 | 22306 | 643 |
| frontend-navbar | pass@1 | 1 | 13813 | 383 |
| frontend-pricing-grid | pass@1 | 1 | 12213 | 345 |
| frontend-signup-form | pass@1 | 1 | 14202 | 404 |
| frontend-todo-app | pass@2 | 2 | 22344 | 652 |
| javascript-alphametics | pass@2 | 2 | 26439 | 759 |
| javascript-zipper | pass@1 | 1 | 4785 | 135 |
| python-forth | FAIL | 2 | 26691 | 752 |
| python-pov | FAIL | 2 | 25343 | 712 |
| python-sgf-parsing | FAIL | 2 | 26244 | 744 |
| reasoning-aime2025-i-05 | pass@1 | 1 | 4657 | 128 |
| reasoning-aime2025-i-08 | pass@1 | 1 | 2471 | 68 |
| reasoning-arc-0c786b71 | pass@1 | 1 | 6758 | 188 |
| rust-decimal | FAIL | 2 | 18611 | 532 |
| rust-doubly-linked-list | FAIL | 2 | 30305 | 871 |
