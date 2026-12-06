# Results: Ornith-fast__p4m-base-rustfix-exam3-a

- Date: 2026-12-06 06:12
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 33, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20; later flags win) + overrides: -ctk f16 -ctv f16 --reasoning-budget 9000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now.

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| rust | 12 | 0 | 3 |
| **Total** | **12** | **0 (0%)** | **3 (25%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| rust-bit-set | FAIL | 2 | 13379 | 359 |
| rust-csv | FAIL | 2 | 11833 | 316 |
| rust-event-bus | pass@2 | 2 | 10836 | 288 |
| rust-expr-eval | FAIL | 2 | 14870 | 398 |
| rust-generic-matrix | FAIL | 2 | 12620 | 337 |
| rust-lru-cache | FAIL | 2 | 18992 | 505 |
| rust-polynomial | FAIL | 2 | 13358 | 360 |
| rust-rate-limiter | FAIL | 2 | 14870 | 394 |
| rust-semver | pass@2 | 2 | 13812 | 372 |
| rust-task-plan | FAIL | 2 | 12261 | 330 |
| rust-text-wrap | pass@2 | 2 | 19910 | 525 |
| rust-tree-map | FAIL | 2 | 22832 | 610 |
