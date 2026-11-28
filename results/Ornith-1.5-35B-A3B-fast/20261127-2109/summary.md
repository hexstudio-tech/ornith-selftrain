# Results: Ornith-1.5-35B-A3B-fast

- Date: 2026-11-27 21:09
- Endpoint: http://127.0.0.1:8002/v1
- Server config: llama.cpp llama-35b-fast.sh: Ornith-1.5-35B-A3B Q4_K_M (imatrix), -ngl 99 -ncmoe 36, ctx 49152, flash-attn, KV cache q4_0, temp 0.6 top-p 0.95 top-k 20, thinking on (template default); RTX 4060 8GB + Ryzen 5 7600 + 32GB DDR5

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| c | 2 | 0 | 1 |
| frontend | 5 | 2 | 4 |
| javascript | 2 | 0 | 2 |
| python | 3 | 0 | 1 |
| reasoning | 3 | 3 | 3 |
| rust | 2 | 0 | 0 |
| **Total** | **17** | **5 (29%)** | **11 (65%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| c-react | pass@2 | 2 | 37793 | 1148 |
| c-wordy | FAIL | 2 | 34250 | 1045 |
| frontend-data-table | FAIL | 2 | 36700 | 1627 |
| frontend-navbar | pass@1 | 1 | 8649 | 254 |
| frontend-pricing-grid | pass@1 | 1 | 20606 | 622 |
| frontend-signup-form | pass@2 | 2 | 31356 | 960 |
| frontend-todo-app | pass@2 | 2 | 34783 | 1058 |
| javascript-alphametics | pass@2 | 2 | 3925 | 120 |
| javascript-zipper | pass@2 | 2 | 8486 | 257 |
| python-forth | FAIL | 2 | 41457 | 1262 |
| python-pov | pass@2 | 2 | 20879 | 638 |
| python-sgf-parsing | FAIL | 2 | 48000 | 1475 |
| reasoning-aime2025-i-05 | pass@1 | 1 | 8360 | 244 |
| reasoning-aime2025-i-08 | pass@1 | 1 | 2077 | 61 |
| reasoning-arc-0c786b71 | pass@1 | 1 | 5542 | 164 |
| rust-decimal | FAIL | 2 | 48000 | 1467 |
| rust-doubly-linked-list | FAIL | 2 | 48000 | 1483 |
