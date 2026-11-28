# Results: Ornith-fast__budget12k-kvf16

- Date: 2026-11-28 18:45
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20) + overrides: --reasoning-budget 12000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now. -ctk f16 -ctv f16

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| c | 2 | 1 | 1 |
| frontend | 5 | 4 | 5 |
| javascript | 2 | 1 | 1 |
| python | 3 | 0 | 2 |
| reasoning | 3 | 3 | 3 |
| rust | 2 | 0 | 0 |
| **Total** | **17** | **9 (53%)** | **12 (71%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| c-react | FAIL | 2 | 27981 | 806 |
| c-wordy | pass@1 | 1 | 11761 | 332 |
| frontend-data-table | pass@1 | 1 | 14914 | 429 |
| frontend-navbar | pass@1 | 1 | 13808 | 391 |
| frontend-pricing-grid | pass@1 | 1 | 14023 | 398 |
| frontend-signup-form | pass@2 | 2 | 27932 | 806 |
| frontend-todo-app | pass@1 | 1 | 15088 | 430 |
| javascript-alphametics | FAIL | 2 | 20520 | 588 |
| javascript-zipper | pass@1 | 1 | 12668 | 361 |
| python-forth | FAIL | 2 | 26190 | 752 |
| python-pov | pass@2 | 2 | 13811 | 402 |
| python-sgf-parsing | pass@2 | 2 | 24595 | 706 |
| reasoning-aime2025-i-05 | pass@1 | 1 | 9323 | 263 |
| reasoning-aime2025-i-08 | pass@1 | 1 | 2782 | 79 |
| reasoning-arc-0c786b71 | pass@1 | 1 | 5781 | 165 |
| rust-decimal | FAIL | 2 | 18527 | 536 |
| rust-doubly-linked-list | FAIL | 2 | 39706 | 1180 |
