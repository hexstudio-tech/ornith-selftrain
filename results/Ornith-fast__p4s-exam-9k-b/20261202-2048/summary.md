# Results: Ornith-fast__p4s-exam-9k-b

- Date: 2026-12-02 20:48
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20; later flags win) + overrides: -ncmoe 40 -ctk f16 -ctv f16 --reasoning-budget 9000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now.

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| bash | 1 | 0 | 0 |
| c | 2 | 1 | 1 |
| frontend | 5 | 2 | 3 |
| javascript | 2 | 1 | 1 |
| python | 3 | 0 | 1 |
| reasoning | 3 | 3 | 3 |
| rust | 2 | 0 | 0 |
| **Total** | **18** | **7 (39%)** | **9 (50%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| bash-prune-snapshots | FAIL | 2 | 22798 | 709 |
| c-react | FAIL | 2 | 35198 | 1141 |
| c-wordy | pass@1 | 1 | 9812 | 328 |
| frontend-data-table | FAIL | 2 | 23778 | 758 |
| frontend-navbar | pass@1 | 1 | 10765 | 319 |
| frontend-pricing-grid | pass@1 | 1 | 10974 | 326 |
| frontend-signup-form | pass@2 | 2 | 14529 | 447 |
| frontend-todo-app | FAIL | 2 | 24730 | 759 |
| javascript-alphametics | FAIL | 2 | 11783 | 358 |
| javascript-zipper | pass@1 | 1 | 9742 | 290 |
| python-forth | FAIL | 2 | 18760 | 568 |
| python-pov | pass@2 | 2 | 19154 | 578 |
| python-sgf-parsing | FAIL | 2 | 20412 | 619 |
| reasoning-aime2025-i-05 | pass@1 | 1 | 8445 | 249 |
| reasoning-aime2025-i-08 | pass@1 | 1 | 2699 | 80 |
| reasoning-arc-0c786b71 | pass@1 | 1 | 5526 | 166 |
| rust-decimal | FAIL | 2 | 16846 | 530 |
| rust-doubly-linked-list | FAIL | 2 | 20411 | 674 |
