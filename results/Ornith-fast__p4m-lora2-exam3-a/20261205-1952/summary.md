# Results: Ornith-fast__p4m-lora2-exam3-a

- Date: 2026-12-05 19:52
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 33, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20; later flags win) + overrides: -ctk f16 -ctv f16 --reasoning-budget 9000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now. --lora results/phase4/lora2/lora/lora.gguf

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| bash | 2 | 0 | 0 |
| frontend | 1 | 1 | 1 |
| javascript | 2 | 0 | 1 |
| python | 3 | 0 | 2 |
| rust | 12 | 0 | 2 |
| **Total** | **20** | **1 (5%)** | **6 (30%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| bash-log-report | FAIL | 2 | 19923 | 586 |
| bash-todo | FAIL | 2 | 21322 | 613 |
| frontend-tabs | pass@1 | 1 | 11156 | 311 |
| javascript-mini-template | pass@2 | 2 | 13202 | 372 |
| javascript-query-string | FAIL | 2 | 20472 | 569 |
| python-cron-next | pass@2 | 2 | 20912 | 577 |
| python-ini-config | pass@2 | 2 | 25447 | 723 |
| python-json-patch | FAIL | 2 | 13420 | 374 |
| rust-bit-set | FAIL | 2 | 13878 | 389 |
| rust-csv | FAIL | 2 | 21552 | 594 |
| rust-event-bus | FAIL | 2 | 9798 | 270 |
| rust-expr-eval | FAIL | 2 | 14507 | 404 |
| rust-generic-matrix | FAIL | 2 | 12634 | 350 |
| rust-lru-cache | FAIL | 2 | 13554 | 376 |
| rust-polynomial | pass@2 | 2 | 12593 | 349 |
| rust-rate-limiter | FAIL | 2 | 20046 | 552 |
| rust-semver | FAIL | 2 | 14349 | 399 |
| rust-task-plan | FAIL | 2 | 14003 | 388 |
| rust-text-wrap | pass@2 | 2 | 11993 | 331 |
| rust-tree-map | FAIL | 2 | 22117 | 613 |
