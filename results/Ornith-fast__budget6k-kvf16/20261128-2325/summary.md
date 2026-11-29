# Results: Ornith-fast__budget6k-kvf16

- Date: 2026-11-28 23:25
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20) + overrides: --reasoning-budget 6000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now. -ctk f16 -ctv f16

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| c | 2 | 1 | 1 |
| frontend | 5 | 3 | 5 |
| javascript | 2 | 2 | 2 |
| python | 3 | 0 | 0 |
| reasoning | 3 | 3 | 3 |
| rust | 2 | 0 | 0 |
| **Total** | **17** | **9 (53%)** | **11 (65%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| c-react | FAIL | 2 | 18666 | 534 |
| c-wordy | pass@1 | 1 | 8218 | 227 |
| frontend-data-table | pass@2 | 2 | 17674 | 514 |
| frontend-navbar | pass@1 | 1 | 7339 | 203 |
| frontend-pricing-grid | pass@1 | 1 | 8168 | 227 |
| frontend-signup-form | pass@2 | 2 | 15849 | 452 |
| frontend-todo-app | pass@1 | 1 | 8865 | 246 |
| javascript-alphametics | pass@1 | 1 | 6738 | 186 |
| javascript-zipper | pass@1 | 1 | 6674 | 186 |
| python-forth | FAIL | 2 | 13702 | 386 |
| python-pov | FAIL | 2 | 7323 | 217 |
| python-sgf-parsing | FAIL | 2 | 14211 | 410 |
| reasoning-aime2025-i-05 | pass@1 | 1 | 6721 | 185 |
| reasoning-aime2025-i-08 | pass@1 | 1 | 3115 | 86 |
| reasoning-arc-0c786b71 | pass@1 | 1 | 6165 | 173 |
| rust-decimal | FAIL | 2 | 12186 | 353 |
| rust-doubly-linked-list | FAIL | 2 | 19649 | 594 |
