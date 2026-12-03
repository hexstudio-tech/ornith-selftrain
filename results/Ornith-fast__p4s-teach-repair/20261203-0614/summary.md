# Results: Ornith-fast__p4s-teach-repair

- Date: 2026-12-03 06:14
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20; later flags win) + overrides: -ncmoe 40 -ctk f16 -ctv f16 --reasoning-budget 9000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now.

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| bash | 6 | 0 | 1 |
| rust | 4 | 0 | 2 |
| **Total** | **10** | **0 (0%)** | **3 (30%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| bash-list-ops__s1 | FAIL | 5 | 50130 | 1543 |
| bash-list-ops__s2 | FAIL | 5 | 50364 | 1543 |
| bash-rail-fence-cipher__s1 | FAIL | 5 | 49609 | 1522 |
| bash-rail-fence-cipher__s2 | pass@5 | 5 | 32422 | 1012 |
| bash-satellite__s1 | FAIL | 5 | 20703 | 933 |
| bash-satellite__s2 | FAIL | 5 | 40575 | 1258 |
| rust-fizzy__s1 | FAIL | 5 | 58659 | 1806 |
| rust-fizzy__s2 | pass@4 | 4 | 28258 | 868 |
| rust-xorcism__s1 | pass@2 | 2 | 20726 | 629 |
| rust-xorcism__s2 | FAIL | 5 | 66678 | 2136 |
