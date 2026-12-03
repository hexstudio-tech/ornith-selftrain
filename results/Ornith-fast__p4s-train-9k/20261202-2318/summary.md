# Results: Ornith-fast__p4s-train-9k

- Date: 2026-12-02 23:18
- Endpoint: http://127.0.0.1:9102/v1
- Server config: fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20; later flags win) + overrides: -ncmoe 40 -ctk f16 -ctv f16 --reasoning-budget 9000 --reasoning-budget-message 

Time is up. Stop thinking and write the final answer now.

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| bash | 12 | 0 | 0 |
| c | 8 | 7 | 8 |
| javascript | 8 | 2 | 5 |
| python | 8 | 2 | 6 |
| rust | 44 | 21 | 30 |
| **Total** | **80** | **32 (40%)** | **49 (61%)** |

| Task | Result | Attempts | Completion tokens | Seconds |
|---|---|---|---|---|
| bash-list-ops__s1 | FAIL | 2 | 22547 | 733 |
| bash-list-ops__s2 | FAIL | 2 | 19774 | 621 |
| bash-list-ops__s3 | FAIL | 2 | 33837 | 1023 |
| bash-list-ops__s4 | FAIL | 2 | 20321 | 611 |
| bash-rail-fence-cipher__s1 | FAIL | 2 | 21345 | 660 |
| bash-rail-fence-cipher__s2 | FAIL | 2 | 19956 | 598 |
| bash-rail-fence-cipher__s3 | FAIL | 2 | 19927 | 605 |
| bash-rail-fence-cipher__s4 | FAIL | 2 | 19970 | 599 |
| bash-satellite__s1 | FAIL | 2 | 19938 | 596 |
| bash-satellite__s2 | FAIL | 2 | 16405 | 490 |
| bash-satellite__s3 | FAIL | 2 | 19812 | 590 |
| bash-satellite__s4 | FAIL | 2 | 20261 | 605 |
| c-binary-search-tree__s1 | pass@1 | 1 | 1624 | 51 |
| c-binary-search-tree__s2 | pass@1 | 1 | 2649 | 77 |
| c-binary-search-tree__s3 | pass@1 | 1 | 1729 | 51 |
| c-binary-search-tree__s4 | pass@2 | 2 | 11937 | 358 |
| c-linked-list__s1 | pass@1 | 1 | 2726 | 83 |
| c-linked-list__s2 | pass@1 | 1 | 2456 | 71 |
| c-linked-list__s3 | pass@1 | 1 | 2287 | 66 |
| c-linked-list__s4 | pass@1 | 1 | 2619 | 76 |
| javascript-connect__s1 | FAIL | 2 | 19754 | 593 |
| javascript-connect__s2 | pass@1 | 1 | 9992 | 294 |
| javascript-connect__s3 | FAIL | 2 | 19402 | 578 |
| javascript-connect__s4 | pass@1 | 1 | 9920 | 291 |
| javascript-simple-linked-list__s1 | pass@2 | 2 | 11123 | 339 |
| javascript-simple-linked-list__s2 | FAIL | 2 | 4406 | 138 |
| javascript-simple-linked-list__s3 | pass@2 | 2 | 15025 | 448 |
| javascript-simple-linked-list__s4 | pass@2 | 2 | 8618 | 259 |
| python-rest-api__s1 | FAIL | 2 | 11603 | 355 |
| python-rest-api__s2 | pass@2 | 2 | 11178 | 339 |
| python-rest-api__s3 | FAIL | 2 | 18408 | 552 |
| python-rest-api__s4 | pass@2 | 2 | 11094 | 336 |
| python-satellite__s1 | pass@1 | 1 | 2003 | 62 |
| python-satellite__s2 | pass@1 | 1 | 6434 | 188 |
| python-satellite__s3 | pass@2 | 2 | 2553 | 82 |
| python-satellite__s4 | pass@2 | 2 | 3440 | 108 |
| rust-circular-buffer__s1 | FAIL | 2 | 19278 | 577 |
| rust-circular-buffer__s2 | pass@1 | 1 | 8806 | 259 |
| rust-circular-buffer__s3 | pass@1 | 1 | 9526 | 280 |
| rust-circular-buffer__s4 | pass@2 | 2 | 10505 | 316 |
| rust-clock__s1 | pass@1 | 1 | 2584 | 77 |
| rust-clock__s2 | pass@1 | 1 | 1139 | 33 |
| rust-clock__s3 | pass@1 | 1 | 2301 | 67 |
| rust-clock__s4 | FAIL | 2 | 4448 | 134 |
| rust-fizzy__s1 | FAIL | 2 | 20300 | 611 |
| rust-fizzy__s2 | FAIL | 2 | 16863 | 508 |
| rust-fizzy__s3 | FAIL | 2 | 14326 | 430 |
| rust-fizzy__s4 | FAIL | 2 | 20813 | 626 |
| rust-luhn-trait__s1 | pass@1 | 1 | 9556 | 283 |
| rust-luhn-trait__s2 | pass@2 | 2 | 9755 | 292 |
| rust-luhn-trait__s3 | pass@1 | 1 | 9706 | 285 |
| rust-luhn-trait__s4 | pass@1 | 1 | 2459 | 72 |
| rust-macros__s1 | FAIL | 2 | 11020 | 334 |
| rust-macros__s2 | pass@2 | 2 | 3342 | 104 |
| rust-macros__s3 | pass@2 | 2 | 2509 | 80 |
| rust-macros__s4 | pass@2 | 2 | 5652 | 172 |
| rust-paasio__s1 | pass@1 | 1 | 7952 | 237 |
| rust-paasio__s2 | pass@2 | 2 | 4873 | 151 |
| rust-paasio__s3 | pass@1 | 1 | 3613 | 105 |
| rust-paasio__s4 | FAIL | 2 | 23308 | 696 |
| rust-parallel-letter-frequency__s1 | pass@1 | 1 | 9457 | 281 |
| rust-parallel-letter-frequency__s2 | pass@2 | 2 | 10923 | 327 |
| rust-parallel-letter-frequency__s3 | pass@1 | 1 | 9577 | 281 |
| rust-parallel-letter-frequency__s4 | FAIL | 2 | 8437 | 254 |
| rust-robot-simulator__s1 | pass@1 | 1 | 783 | 26 |
| rust-robot-simulator__s2 | pass@1 | 1 | 1850 | 54 |
| rust-robot-simulator__s3 | pass@1 | 1 | 1315 | 38 |
| rust-robot-simulator__s4 | pass@1 | 1 | 1305 | 38 |
| rust-simple-linked-list__s1 | pass@2 | 2 | 4633 | 146 |
| rust-simple-linked-list__s2 | pass@2 | 2 | 10778 | 323 |
| rust-simple-linked-list__s3 | pass@1 | 1 | 4182 | 122 |
| rust-simple-linked-list__s4 | FAIL | 2 | 11274 | 339 |
| rust-sublist__s1 | pass@1 | 1 | 2779 | 84 |
| rust-sublist__s2 | pass@1 | 1 | 1369 | 40 |
| rust-sublist__s3 | pass@1 | 1 | 1792 | 52 |
| rust-sublist__s4 | pass@1 | 1 | 1645 | 48 |
| rust-xorcism__s1 | FAIL | 2 | 16506 | 503 |
| rust-xorcism__s2 | FAIL | 2 | 13338 | 401 |
| rust-xorcism__s3 | FAIL | 2 | 21512 | 650 |
| rust-xorcism__s4 | FAIL | 2 | 21496 | 648 |
