# Results: Ornith-fast__budget12k-kvf16-temp1

- Date: 2026-11-29 10:33
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20) + overrides: --reasoning-budget 12000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now. -ctk f16 -ctv f16 --temp 1.0

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| c | 2 | 0 | 1 |
| frontend | 5 | 2 | 4 |
| javascript | 2 | 0 | 1 |
| python | 3 | 0 | 0 |
| reasoning | 3 | 3 | 3 |
| rust | 2 | 0 | 0 |
| **Total** | **17** | **5 (29%)** | **9 (53%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| c-react | FAIL | 2 | 28311 | 802 |
| c-wordy | pass@2 | 2 | 20319 | 568 |
| frontend-data-table | pass@2 | 2 | 26967 | 776 |
| frontend-navbar | FAIL | 2 | 28386 | 804 |
| frontend-pricing-grid | pass@1 | 1 | 13794 | 385 |
| frontend-signup-form | pass@1 | 1 | 14351 | 401 |
| frontend-todo-app | pass@2 | 2 | 17387 | 501 |
| javascript-alphametics | FAIL | 2 | 17557 | 496 |
| javascript-zipper | pass@2 | 2 | 13239 | 374 |
| python-forth | FAIL | 2 | 26711 | 754 |
| python-pov | FAIL | 2 | 14888 | 423 |
| python-sgf-parsing | FAIL | 2 | 26223 | 744 |
| reasoning-aime2025-i-05 | pass@1 | 1 | 9803 | 270 |
| reasoning-aime2025-i-08 | pass@1 | 1 | 3785 | 104 |
| reasoning-arc-0c786b71 | pass@1 | 1 | 7062 | 196 |
| rust-decimal | FAIL | 2 | 17299 | 494 |
| rust-doubly-linked-list | FAIL | 2 | 33661 | 970 |
