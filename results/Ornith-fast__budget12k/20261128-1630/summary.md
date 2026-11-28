# Results: Ornith-fast__budget12k

- Date: 2026-11-28 16:30
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20) + overrides: --reasoning-budget 12000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now.

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| c | 2 | 1 | 1 |
| frontend | 5 | 3 | 5 |
| javascript | 2 | 1 | 1 |
| python | 3 | 0 | 0 |
| reasoning | 3 | 3 | 3 |
| rust | 2 | 0 | 0 |
| **Total** | **17** | **8 (47%)** | **10 (59%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| c-react | FAIL | 2 | 19104 | 559 |
| c-wordy | pass@1 | 1 | 9635 | 269 |
| frontend-data-table | pass@1 | 1 | 14496 | 415 |
| frontend-navbar | pass@2 | 2 | 29030 | 838 |
| frontend-pricing-grid | pass@1 | 1 | 14135 | 399 |
| frontend-signup-form | pass@1 | 1 | 13979 | 395 |
| frontend-todo-app | pass@2 | 2 | 15820 | 463 |
| javascript-alphametics | FAIL | 2 | 26652 | 762 |
| javascript-zipper | pass@1 | 1 | 3947 | 111 |
| python-forth | FAIL | 2 | 28101 | 806 |
| python-pov | FAIL | 2 | 13788 | 397 |
| python-sgf-parsing | FAIL | 2 | 26419 | 788 |
| reasoning-aime2025-i-05 | pass@1 | 1 | 7727 | 219 |
| reasoning-aime2025-i-08 | pass@1 | 1 | 5885 | 167 |
| reasoning-arc-0c786b71 | pass@1 | 1 | 12817 | 369 |
| rust-decimal | FAIL | 2 | 19582 | 577 |
| rust-doubly-linked-list | FAIL | 2 | 17551 | 527 |
