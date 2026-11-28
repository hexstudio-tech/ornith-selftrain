# Third-party material

🇬🇧 English · 🇮🇹 [Italiano](THIRD_PARTY.it.md)

| Material | Where | Source | Pinned commit | License |
|---|---|---|---|---|
| Python, JavaScript, Rust exercises (forth, pov, sgf-parsing, alphametics, zipper, decimal, doubly-linked-list) | `bench/tasks/{python,javascript,rust}-*` | [Aider-AI/polyglot-benchmark](https://github.com/Aider-AI/polyglot-benchmark) (from Exercism) | `7e0611e77b54e2dea774cdc0aa00cf9f7ed6144f` | MIT (Exercism) |
| C exercises (react, wordy), incl. the Unity test framework | `bench/tasks/c-*` | [exercism/c](https://github.com/exercism/c) | `7515d208a3b7aeb4749e0f6790b0ecdbd07498f7` | MIT (Unity: MIT) |
| ARC-AGI-1 evaluation task `0c786b71` | `bench/tasks/reasoning-arc-0c786b71` | [fchollet/ARC-AGI](https://github.com/fchollet/ARC-AGI) | `399030444e0ab0cc8b4e199870fb20b863846f34` | Apache-2.0 |
| AIME 2025 I, problems 5 and 8 | `bench/tasks/reasoning-aime2025-*` | [AoPS wiki](https://artofproblemsolving.com/wiki/index.php/2025_AIME_I_Problems) | — | © Mathematical Association of America; quoted for non-commercial evaluation |

Exercism exercises are imported with `scripts/import_exercises.py`. As in Aider's benchmark, skipped tests are
un-skipped (`xtest` → `test` in JS, `TEST_IGNORE()` removed in C, `--include-ignored` in Rust) and `.meta/example.*`
is kept as `reference/` to validate each task. The front-end tasks are original to this repository (PolyForm Noncommercial 1.0.0).
