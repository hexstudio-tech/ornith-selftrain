# Results: Ornith-fast__p3-cvec-mid-random-s0.03

- Date: 2026-12-01 07:59
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20; later flags win) + overrides: -ctk f16 -ctv f16 --reasoning-budget 12000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now. --control-vector-scaled results/phase3/vectors/random-0.gguf:0.03 --control-vector-layer-range 10 25

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| c | 2 | 1 | 2 |
| frontend | 5 | 2 | 3 |
| javascript | 2 | 1 | 2 |
| python | 3 | 0 | 1 |
| reasoning | 3 | 3 | 3 |
| rust | 2 | 0 | 0 |
| **Total** | **17** | **7 (41%)** | **11 (65%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| c-react | pass@2 | 2 | 19623 | 559 |
| c-wordy | pass@1 | 1 | 13044 | 364 |
| frontend-data-table | FAIL | 2 | 29530 | 854 |
| frontend-navbar | pass@1 | 1 | 10037 | 279 |
| frontend-pricing-grid | pass@1 | 1 | 14509 | 407 |
| frontend-signup-form | pass@2 | 2 | 25780 | 737 |
| frontend-todo-app | FAIL | 2 | 29833 | 858 |
| javascript-alphametics | pass@2 | 2 | 12438 | 354 |
| javascript-zipper | pass@1 | 1 | 12704 | 356 |
| python-forth | FAIL | 2 | 21429 | 604 |
| python-pov | pass@2 | 2 | 10217 | 293 |
| python-sgf-parsing | FAIL | 2 | 24911 | 710 |
| reasoning-aime2025-i-05 | pass@1 | 1 | 6472 | 179 |
| reasoning-aime2025-i-08 | pass@1 | 1 | 3576 | 99 |
| reasoning-arc-0c786b71 | pass@1 | 1 | 6580 | 184 |
| rust-decimal | FAIL | 2 | 18613 | 535 |
| rust-doubly-linked-list | FAIL | 2 | 17927 | 524 |
