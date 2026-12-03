# Results: Ornith-fast__p4s-teach-hint

- Date: 2026-12-03 10:26
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20; later flags win) + overrides: -ncmoe 40 -ctk f16 -ctv f16 --reasoning-budget 9000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now.

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| bash | 8 | 8 | 8 |
| rust | 4 | 4 | 4 |
| **Total** | **12** | **12 (100%)** | **12 (100%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| bash-list-ops__s1 | pass@1 | 1 | 7986 | 243 |
| bash-list-ops__s2 | pass@1 | 1 | 8733 | 257 |
| bash-list-ops__s3 | pass@1 | 1 | 9859 | 291 |
| bash-list-ops__s4 | pass@1 | 1 | 9787 | 289 |
| bash-satellite__s1 | pass@1 | 1 | 9756 | 293 |
| bash-satellite__s2 | pass@1 | 1 | 9733 | 287 |
| bash-satellite__s3 | pass@1 | 1 | 9944 | 293 |
| bash-satellite__s4 | pass@1 | 1 | 9850 | 291 |
| rust-xorcism__s1 | pass@1 | 1 | 10915 | 334 |
| rust-xorcism__s2 | pass@1 | 1 | 10931 | 324 |
| rust-xorcism__s3 | pass@1 | 1 | 11095 | 329 |
| rust-xorcism__s4 | pass@1 | 1 | 10971 | 325 |
