# Results: Ornith-fast__p4s-lora-9k-b

- Date: 2026-12-03 16:28
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20; later flags win) + overrides: -ncmoe 40 -ctk f16 -ctv f16 --reasoning-budget 9000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now. --lora results/phase4/small/lora/lora.gguf

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| bash | 1 | 0 | 0 |
| c | 2 | 1 | 1 |
| frontend | 5 | 3 | 5 |
| javascript | 2 | 2 | 2 |
| python | 3 | 0 | 2 |
| reasoning | 3 | 3 | 3 |
| rust | 2 | 0 | 0 |
| **Total** | **18** | **9 (50%)** | **13 (72%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| bash-prune-snapshots | FAIL | 2 | 27001 | 898 |
| c-react | FAIL | 2 | 16089 | 528 |
| c-wordy | pass@1 | 1 | 10511 | 343 |
| frontend-data-table | pass@1 | 1 | 11104 | 361 |
| frontend-navbar | pass@1 | 1 | 10866 | 471 |
| frontend-pricing-grid | pass@1 | 1 | 10950 | 1240 |
| frontend-signup-form | pass@2 | 2 | 22213 | 1158 |
| frontend-todo-app | pass@2 | 2 | 16046 | 1121 |
| javascript-alphametics | pass@1 | 1 | 2974 | 120 |
| javascript-zipper | pass@1 | 1 | 1649 | 69 |
| python-forth | FAIL | 2 | 20139 | 926 |
| python-pov | pass@2 | 2 | 10730 | 351 |
| python-sgf-parsing | pass@2 | 2 | 20096 | 659 |
| reasoning-aime2025-i-05 | pass@1 | 1 | 7206 | 230 |
| reasoning-aime2025-i-08 | pass@1 | 1 | 3438 | 110 |
| reasoning-arc-0c786b71 | pass@1 | 1 | 6095 | 195 |
| rust-decimal | FAIL | 2 | 28758 | 966 |
| rust-doubly-linked-list | FAIL | 2 | 23481 | 974 |
