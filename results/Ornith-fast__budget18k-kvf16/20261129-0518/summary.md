# Results: Ornith-fast__budget18k-kvf16

- Date: 2026-11-29 05:18
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20) + overrides: --reasoning-budget 18000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now. -ctk f16 -ctv f16

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| c | 2 | 0 | 1 |
| frontend | 5 | 3 | 4 |
| javascript | 2 | 2 | 2 |
| python | 3 | 0 | 2 |
| reasoning | 3 | 3 | 3 |
| rust | 2 | 0 | 0 |
| **Total** | **17** | **8 (47%)** | **12 (71%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| c-react | FAIL | 2 | 28626 | 812 |
| c-wordy | pass@2 | 2 | 13199 | 372 |
| frontend-data-table | FAIL | 2 | 31008 | 893 |
| frontend-navbar | pass@1 | 1 | 19863 | 556 |
| frontend-pricing-grid | pass@1 | 1 | 19952 | 560 |
| frontend-signup-form | pass@1 | 1 | 16956 | 475 |
| frontend-todo-app | pass@2 | 2 | 23898 | 685 |
| javascript-alphametics | pass@1 | 1 | 12891 | 357 |
| javascript-zipper | pass@1 | 1 | 7939 | 221 |
| python-forth | pass@2 | 2 | 38081 | 1075 |
| python-pov | FAIL | 2 | 33662 | 951 |
| python-sgf-parsing | pass@2 | 2 | 23970 | 679 |
| reasoning-aime2025-i-05 | pass@1 | 1 | 8698 | 240 |
| reasoning-aime2025-i-08 | pass@1 | 1 | 1926 | 54 |
| reasoning-arc-0c786b71 | pass@1 | 1 | 6953 | 194 |
| rust-decimal | FAIL | 2 | 33281 | 951 |
| rust-doubly-linked-list | FAIL | 2 | 41767 | 1200 |
