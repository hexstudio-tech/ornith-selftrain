# Results: Ornith-fast__p3-cvec-mid-s0.015

- Date: 2026-12-01 12:07
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20; later flags win) + overrides: -ctk f16 -ctv f16 --reasoning-budget 12000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now. --control-vector-scaled results/phase3/vectors/deliver-mean-all.gguf:0.015 --control-vector-layer-range 10 25

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| c | 2 | 0 | 1 |
| frontend | 5 | 4 | 5 |
| javascript | 2 | 2 | 2 |
| python | 3 | 0 | 0 |
| reasoning | 3 | 3 | 3 |
| rust | 2 | 0 | 0 |
| **Total** | **17** | **9 (53%)** | **11 (65%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| c-react | FAIL | 2 | 16167 | 460 |
| c-wordy | pass@2 | 2 | 11303 | 320 |
| frontend-data-table | pass@1 | 1 | 14626 | 415 |
| frontend-navbar | pass@1 | 1 | 12715 | 355 |
| frontend-pricing-grid | pass@1 | 1 | 14301 | 401 |
| frontend-signup-form | pass@2 | 2 | 15805 | 456 |
| frontend-todo-app | pass@1 | 1 | 12832 | 360 |
| javascript-alphametics | pass@1 | 1 | 6907 | 192 |
| javascript-zipper | pass@1 | 1 | 6898 | 194 |
| python-forth | FAIL | 2 | 26451 | 750 |
| python-pov | FAIL | 2 | 14106 | 403 |
| python-sgf-parsing | FAIL | 2 | 26183 | 748 |
| reasoning-aime2025-i-05 | pass@1 | 1 | 7617 | 211 |
| reasoning-aime2025-i-08 | pass@1 | 1 | 2205 | 62 |
| reasoning-arc-0c786b71 | pass@1 | 1 | 6859 | 192 |
| rust-decimal | FAIL | 2 | 26603 | 764 |
| rust-doubly-linked-list | FAIL | 2 | 31279 | 909 |
