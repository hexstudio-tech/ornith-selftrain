# Results: Ornith-fast__budget6k-kvf16

- Date: 2026-11-29 00:53
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20) + overrides: --reasoning-budget 6000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now. -ctk f16 -ctv f16

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| c | 2 | 2 | 2 |
| frontend | 5 | 3 | 4 |
| javascript | 2 | 1 | 1 |
| python | 3 | 0 | 2 |
| reasoning | 3 | 3 | 3 |
| rust | 2 | 0 | 0 |
| **Total** | **17** | **9 (53%)** | **12 (71%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| c-react | pass@1 | 1 | 7733 | 214 |
| c-wordy | pass@1 | 1 | 7023 | 194 |
| frontend-data-table | pass@1 | 1 | 8641 | 244 |
| frontend-navbar | FAIL | 2 | 15501 | 439 |
| frontend-pricing-grid | pass@1 | 1 | 7585 | 211 |
| frontend-signup-form | pass@2 | 2 | 15666 | 447 |
| frontend-todo-app | pass@1 | 1 | 9095 | 252 |
| javascript-alphametics | FAIL | 2 | 13527 | 378 |
| javascript-zipper | pass@1 | 1 | 6793 | 189 |
| python-forth | FAIL | 2 | 15610 | 442 |
| python-pov | pass@2 | 2 | 7349 | 211 |
| python-sgf-parsing | pass@2 | 2 | 14202 | 405 |
| reasoning-aime2025-i-05 | pass@1 | 1 | 5665 | 156 |
| reasoning-aime2025-i-08 | pass@1 | 1 | 1980 | 55 |
| reasoning-arc-0c786b71 | pass@1 | 1 | 6251 | 174 |
| rust-decimal | FAIL | 2 | 12470 | 361 |
| rust-doubly-linked-list | FAIL | 2 | 13524 | 397 |
