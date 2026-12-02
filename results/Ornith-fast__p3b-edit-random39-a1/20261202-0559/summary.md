# Results: Ornith-fast__p3b-edit-random39-a1

- Date: 2026-12-02 05:59
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20; later flags win) + overrides: -ctk f16 -ctv f16 --reasoning-budget 12000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now. --lora-scaled results/phase3b/adapters/random-L39.gguf:1

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| c | 2 | 0 | 0 |
| frontend | 5 | 4 | 5 |
| javascript | 2 | 1 | 2 |
| python | 3 | 0 | 0 |
| reasoning | 3 | 3 | 3 |
| rust | 2 | 0 | 0 |
| **Total** | **17** | **8 (47%)** | **10 (59%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| c-react | FAIL | 2 | 16911 | 693 |
| c-wordy | FAIL | 2 | 15152 | 617 |
| frontend-data-table | pass@1 | 1 | 14597 | 596 |
| frontend-navbar | pass@1 | 1 | 13194 | 532 |
| frontend-pricing-grid | pass@1 | 1 | 13878 | 563 |
| frontend-signup-form | pass@2 | 2 | 24604 | 1011 |
| frontend-todo-app | pass@1 | 1 | 15014 | 608 |
| javascript-alphametics | pass@2 | 2 | 23536 | 959 |
| javascript-zipper | pass@1 | 1 | 3211 | 131 |
| python-forth | FAIL | 2 | 26234 | 1071 |
| python-pov | FAIL | 2 | 13427 | 552 |
| python-sgf-parsing | FAIL | 2 | 26055 | 1068 |
| reasoning-aime2025-i-05 | pass@1 | 1 | 8300 | 333 |
| reasoning-aime2025-i-08 | pass@1 | 1 | 2501 | 101 |
| reasoning-arc-0c786b71 | pass@1 | 1 | 6930 | 281 |
| rust-decimal | FAIL | 2 | 18658 | 769 |
| rust-doubly-linked-list | FAIL | 2 | 20051 | 837 |
