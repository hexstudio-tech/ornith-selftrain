# Results: Ornith-fast__p4m-base-exam3-a

- Date: 2026-12-06 02:05
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 33, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20; later flags win) + overrides: -ctk f16 -ctv f16 --reasoning-budget 9000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now.

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| bash | 2 | 0 | 1 |
| frontend | 1 | 1 | 1 |
| javascript | 2 | 1 | 2 |
| python | 3 | 0 | 1 |
| rust | 12 | 1 | 2 |
| **Total** | **20** | **3 (15%)** | **7 (35%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| bash-log-report | FAIL | 2 | 21853 | 582 |
| bash-todo | pass@2 | 2 | 23023 | 613 |
| frontend-tabs | pass@1 | 1 | 10953 | 286 |
| javascript-mini-template | pass@1 | 1 | 10506 | 274 |
| javascript-query-string | pass@2 | 2 | 35441 | 996 |
| python-cron-next | pass@2 | 2 | 12490 | 332 |
| python-ini-config | FAIL | 2 | 15037 | 414 |
| python-json-patch | FAIL | 2 | 22450 | 599 |
| rust-bit-set | FAIL | 2 | 22096 | 588 |
| rust-csv | FAIL | 2 | 22668 | 606 |
| rust-event-bus | FAIL | 2 | 10995 | 293 |
| rust-expr-eval | FAIL | 2 | 17990 | 493 |
| rust-generic-matrix | FAIL | 2 | 15838 | 421 |
| rust-lru-cache | FAIL | 2 | 26226 | 728 |
| rust-polynomial | FAIL | 2 | 16336 | 445 |
| rust-rate-limiter | FAIL | 2 | 20456 | 544 |
| rust-semver | FAIL | 2 | 14484 | 392 |
| rust-task-plan | pass@1 | 1 | 10469 | 274 |
| rust-text-wrap | pass@2 | 2 | 11930 | 316 |
| rust-tree-map | FAIL | 2 | 25666 | 685 |
