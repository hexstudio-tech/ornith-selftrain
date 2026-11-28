# Materiale di terzi

🇬🇧 [English](THIRD_PARTY.md) · 🇮🇹 Italiano

| Materiale | Dove | Fonte | Commit fissato | Licenza |
|---|---|---|---|---|
| Esercizi Python, JavaScript, Rust (forth, pov, sgf-parsing, alphametics, zipper, decimal, doubly-linked-list) | `bench/tasks/{python,javascript,rust}-*` | [Aider-AI/polyglot-benchmark](https://github.com/Aider-AI/polyglot-benchmark) (da Exercism) | `7e0611e77b54e2dea774cdc0aa00cf9f7ed6144f` | MIT (Exercism) |
| Esercizi C (react, wordy), compreso il framework di test Unity | `bench/tasks/c-*` | [exercism/c](https://github.com/exercism/c) | `7515d208a3b7aeb4749e0f6790b0ecdbd07498f7` | MIT (Unity: MIT) |
| Task ARC-AGI-1 del set di valutazione `0c786b71` | `bench/tasks/reasoning-arc-0c786b71` | [fchollet/ARC-AGI](https://github.com/fchollet/ARC-AGI) | `399030444e0ab0cc8b4e199870fb20b863846f34` | Apache-2.0 |
| AIME 2025 I, problemi 5 e 8 | `bench/tasks/reasoning-aime2025-*` | [AoPS wiki](https://artofproblemsolving.com/wiki/index.php/2025_AIME_I_Problems) | — | © Mathematical Association of America; citati per valutazione non commerciale |

Gli esercizi Exercism vengono importati con `scripts/import_exercises.py`. Come nel benchmark di Aider, i test
disattivati vengono riattivati (`xtest` → `test` in JS, `TEST_IGNORE()` rimosso in C, `--include-ignored` in Rust) e
`.meta/example.*` viene conservato come `reference/` per validare ogni task. I task front-end sono originali di questo
repository (PolyForm Noncommercial 1.0.0).
