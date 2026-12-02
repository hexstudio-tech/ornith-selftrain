# Third-party material

🇬🇧 English · 🇮🇹 [Italiano](THIRD_PARTY.it.md)

| Material | Where | Source | Pinned commit | License |
|---|---|---|---|---|
| Python, JavaScript, Rust exercises (forth, pov, sgf-parsing, alphametics, zipper, decimal, doubly-linked-list) | `bench/tasks/{python,javascript,rust}-*` | [Aider-AI/polyglot-benchmark](https://github.com/Aider-AI/polyglot-benchmark) (from Exercism) | `7e0611e77b54e2dea774cdc0aa00cf9f7ed6144f` | MIT (Exercism) |
| C exercises (react, wordy), incl. the Unity test framework | `bench/tasks/c-*` | [exercism/c](https://github.com/exercism/c) | `7515d208a3b7aeb4749e0f6790b0ecdbd07498f7` | MIT (Unity: MIT) |
| ARC-AGI-1 evaluation task `0c786b71` | `bench/tasks/reasoning-arc-0c786b71` | [fchollet/ARC-AGI](https://github.com/fchollet/ARC-AGI) | `399030444e0ab0cc8b4e199870fb20b863846f34` | Apache-2.0 |
| AIME 2025 I, problems 5 and 8 | `bench/tasks/reasoning-aime2025-*` | [AoPS wiki](https://artofproblemsolving.com/wiki/index.php/2025_AIME_I_Problems) | — | © Mathematical Association of America; quoted for non-commercial evaluation |
| Dev set for phase 3: Python and JavaScript exercises (bowling, book-store, two-bucket, react, poker, ocr-numbers, rectangles, word-search) | `bench/overthink/{python,javascript}-*` | [Aider-AI/polyglot-benchmark](https://github.com/Aider-AI/polyglot-benchmark) (from Exercism) | `7e0611e77b54e2dea774cdc0aa00cf9f7ed6144f` | MIT (Exercism) |
| Dev set for phase 3: AIME 2022–2024 (9 problems); their official solutions are also in `results/phase3/ppl.txt` | `bench/overthink/reasoning-aime*` | [AoPS wiki](https://artofproblemsolving.com/wiki/index.php/AIME_Problems_and_Solutions); answers from [project-numina/aimo-validation-aime](https://huggingface.co/datasets/project-numina/aimo-validation-aime) | — | © Mathematical Association of America; quoted for non-commercial evaluation |
| Dev set for phase 3: MATH Level 5, train split (4 problems); 80 solutions in `results/phase3/ppl.txt` | `bench/overthink/reasoning-math-*` | [EleutherAI/hendrycks_math](https://huggingface.co/datasets/EleutherAI/hendrycks_math) (Hendrycks et al., 2021) | — | MIT |
| Phase 4 sources (local mirror, not committed): full Exercism tracks python/javascript/rust/c/bash and MATH train+test | `sources/` (restored by `scripts/fetch_sources.sh`) | [exercism](https://github.com/exercism), [EleutherAI/hendrycks_math](https://huggingface.co/datasets/EleutherAI/hendrycks_math) | python `479f11b4`, javascript `e9f371a6`, rust `3ecbfa8c`, c `fd2897b3`, bash `c8fd547f`, MATH `21a56338` | MIT |

Exercism exercises are imported with `scripts/import_exercises.py`. As in Aider's benchmark, skipped tests are
un-skipped (`xtest` → `test` in JS, `TEST_IGNORE()` removed in C, `--include-ignored` in Rust) and `.meta/example.*`
is kept as `reference/` to validate each task. The front-end tasks and `bash-prune-snapshots` are original to this repository (PolyForm Noncommercial 1.0.0).
