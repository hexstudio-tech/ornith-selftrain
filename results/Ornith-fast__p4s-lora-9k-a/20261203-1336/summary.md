# Results: Ornith-fast__p4s-lora-9k-a

- Date: 2026-12-03 13:36
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20; later flags win) + overrides: -ncmoe 40 -ctk f16 -ctv f16 --reasoning-budget 9000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now. --lora results/phase4/small/lora/lora.gguf

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| bash | 1 | 0 | 0 |
| c | 2 | 2 | 2 |
| frontend | 5 | 4 | 5 |
| javascript | 2 | 0 | 2 |
| python | 3 | 0 | 1 |
| reasoning | 3 | 3 | 3 |
| rust | 2 | 0 | 0 |
| **Total** | **18** | **9 (50%)** | **13 (72%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| bash-prune-snapshots | FAIL | 2 | 21912 | 714 |
| c-react | pass@1 | 1 | 11279 | 346 |
| c-wordy | pass@1 | 1 | 8759 | 268 |
| frontend-data-table | pass@1 | 1 | 11319 | 354 |
| frontend-navbar | pass@1 | 1 | 9697 | 297 |
| frontend-pricing-grid | pass@1 | 1 | 10914 | 336 |
| frontend-signup-form | pass@2 | 2 | 21666 | 684 |
| frontend-todo-app | pass@1 | 1 | 11288 | 385 |
| javascript-alphametics | pass@2 | 2 | 19022 | 601 |
| javascript-zipper | pass@2 | 2 | 6536 | 209 |
| python-forth | FAIL | 2 | 20250 | 675 |
| python-pov | FAIL | 2 | 10885 | 365 |
| python-sgf-parsing | pass@2 | 2 | 20226 | 680 |
| reasoning-aime2025-i-05 | pass@1 | 1 | 9813 | 318 |
| reasoning-aime2025-i-08 | pass@1 | 1 | 2302 | 72 |
| reasoning-arc-0c786b71 | pass@1 | 1 | 8694 | 280 |
| rust-decimal | FAIL | 2 | 14193 | 471 |
| rust-doubly-linked-list | FAIL | 2 | 14623 | 477 |
