# Results: Ornith-fast__budget12k-kvf16-temp1

- Date: 2026-11-29 08:10
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20) + overrides: --reasoning-budget 12000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now. -ctk f16 -ctv f16 --temp 1.0

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| c | 2 | 1 | 1 |
| frontend | 5 | 2 | 4 |
| javascript | 2 | 0 | 2 |
| python | 3 | 0 | 0 |
| reasoning | 3 | 3 | 3 |
| rust | 2 | 0 | 0 |
| **Total** | **17** | **6 (35%)** | **10 (59%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| c-react | FAIL | 2 | 17339 | 492 |
| c-wordy | pass@1 | 1 | 12991 | 360 |
| frontend-data-table | FAIL | 2 | 25890 | 746 |
| frontend-navbar | pass@1 | 1 | 13827 | 384 |
| frontend-pricing-grid | pass@1 | 1 | 14334 | 400 |
| frontend-signup-form | pass@2 | 2 | 27727 | 789 |
| frontend-todo-app | pass@2 | 2 | 21476 | 617 |
| javascript-alphametics | pass@2 | 2 | 14373 | 405 |
| javascript-zipper | pass@2 | 2 | 9752 | 277 |
| python-forth | FAIL | 2 | 26084 | 734 |
| python-pov | FAIL | 2 | 13248 | 377 |
| python-sgf-parsing | FAIL | 2 | 26665 | 756 |
| reasoning-aime2025-i-05 | pass@1 | 1 | 7990 | 220 |
| reasoning-aime2025-i-08 | pass@1 | 1 | 4483 | 124 |
| reasoning-arc-0c786b71 | pass@1 | 1 | 6403 | 178 |
| rust-decimal | FAIL | 2 | 20685 | 595 |
| rust-doubly-linked-list | FAIL | 2 | 34422 | 1009 |
