# Results: Ornith-fast__p4m-lora2-exam3-b

- Date: 2026-12-05 23:37
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 33, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20; later flags win) + overrides: -ctk f16 -ctv f16 --reasoning-budget 9000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now. --lora results/phase4/lora2/lora/lora.gguf

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| bash | 2 | 0 | 0 |
| frontend | 1 | 1 | 1 |
| javascript | 2 | 0 | 1 |
| python | 3 | 0 | 1 |
| rust | 12 | 0 | 4 |
| **Total** | **20** | **1 (5%)** | **7 (35%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| bash-log-report | FAIL | 2 | 20109 | 557 |
| bash-todo | FAIL | 2 | 21095 | 582 |
| frontend-tabs | pass@1 | 1 | 11007 | 301 |
| javascript-mini-template | FAIL | 2 | 21027 | 583 |
| javascript-query-string | pass@2 | 2 | 20683 | 574 |
| python-cron-next | FAIL | 2 | 11897 | 333 |
| python-ini-config | FAIL | 2 | 21649 | 601 |
| python-json-patch | pass@2 | 2 | 15791 | 435 |
| rust-bit-set | FAIL | 2 | 22210 | 614 |
| rust-csv | pass@2 | 2 | 12131 | 337 |
| rust-event-bus | pass@2 | 2 | 11775 | 323 |
| rust-expr-eval | FAIL | 2 | 14676 | 410 |
| rust-generic-matrix | FAIL | 2 | 12617 | 349 |
| rust-lru-cache | FAIL | 2 | 14190 | 392 |
| rust-polynomial | pass@2 | 2 | 10316 | 287 |
| rust-rate-limiter | FAIL | 2 | 11757 | 324 |
| rust-semver | FAIL | 2 | 13930 | 389 |
| rust-task-plan | pass@2 | 2 | 11907 | 329 |
| rust-text-wrap | FAIL | 2 | 20488 | 560 |
| rust-tree-map | FAIL | 2 | 19516 | 540 |
