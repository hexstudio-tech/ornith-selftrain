# Results: Ornith-fast__p4m-lora2-rustfix-exam3-a

- Date: 2026-12-06 04:52
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 33, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20; later flags win) + overrides: -ctk f16 -ctv f16 --reasoning-budget 9000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now. --lora results/phase4/lora2/lora/lora.gguf

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| rust | 12 | 2 | 4 |
| **Total** | **12** | **2 (17%)** | **4 (33%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| rust-bit-set | FAIL | 2 | 13343 | 378 |
| rust-csv | pass@1 | 1 | 10482 | 287 |
| rust-event-bus | pass@1 | 1 | 10059 | 275 |
| rust-expr-eval | FAIL | 2 | 25204 | 706 |
| rust-generic-matrix | FAIL | 2 | 13553 | 374 |
| rust-lru-cache | FAIL | 2 | 15761 | 438 |
| rust-polynomial | FAIL | 2 | 12950 | 358 |
| rust-rate-limiter | FAIL | 2 | 11422 | 316 |
| rust-semver | FAIL | 2 | 18139 | 510 |
| rust-task-plan | pass@2 | 2 | 11833 | 327 |
| rust-text-wrap | pass@2 | 2 | 12918 | 354 |
| rust-tree-map | FAIL | 2 | 16822 | 468 |
