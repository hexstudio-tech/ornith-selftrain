# Results: Ornith-fast__budget18k-kvf16

- Date: 2026-11-29 02:13
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20) + overrides: --reasoning-budget 18000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now. -ctk f16 -ctv f16

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| c | 2 | 0 | 2 |
| frontend | 5 | 3 | 5 |
| javascript | 2 | 1 | 1 |
| python | 3 | 0 | 2 |
| reasoning | 3 | 2 | 2 |
| rust | 2 | 0 | 0 |
| **Total** | **17** | **6 (35%)** | **12 (71%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| c-react | pass@2 | 2 | 22848 | 649 |
| c-wordy | pass@2 | 2 | 21306 | 605 |
| frontend-data-table | pass@2 | 2 | 34364 | 986 |
| frontend-navbar | pass@1 | 1 | 19948 | 558 |
| frontend-pricing-grid | pass@1 | 1 | 17462 | 488 |
| frontend-signup-form | pass@2 | 2 | 39900 | 1134 |
| frontend-todo-app | pass@1 | 1 | 21092 | 593 |
| javascript-alphametics | FAIL | 2 | 20407 | 575 |
| javascript-zipper | pass@1 | 1 | 18695 | 524 |
| python-forth | pass@2 | 2 | 33282 | 943 |
| python-pov | pass@2 | 2 | 20856 | 590 |
| python-sgf-parsing | FAIL | 2 | 38189 | 1084 |
| reasoning-aime2025-i-05 | pass@1 | 1 | 8130 | 224 |
| reasoning-aime2025-i-08 | pass@1 | 1 | 1959 | 55 |
| reasoning-arc-0c786b71 | FAIL | 1 | 5569 | 155 |
| rust-decimal | FAIL | 2 | 24115 | 688 |
| rust-doubly-linked-list | FAIL | 2 | 38095 | 1110 |
