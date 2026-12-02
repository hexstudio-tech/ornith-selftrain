# Materiale di terzi

🇬🇧 [English](THIRD_PARTY.md) · 🇮🇹 Italiano

| Materiale | Dove | Fonte | Commit fissato | Licenza |
|---|---|---|---|---|
| Esercizi Python, JavaScript, Rust (forth, pov, sgf-parsing, alphametics, zipper, decimal, doubly-linked-list) | `bench/tasks/{python,javascript,rust}-*` | [Aider-AI/polyglot-benchmark](https://github.com/Aider-AI/polyglot-benchmark) (da Exercism) | `7e0611e77b54e2dea774cdc0aa00cf9f7ed6144f` | MIT (Exercism) |
| Esercizi C (react, wordy), compreso il framework di test Unity | `bench/tasks/c-*` | [exercism/c](https://github.com/exercism/c) | `7515d208a3b7aeb4749e0f6790b0ecdbd07498f7` | MIT (Unity: MIT) |
| Task ARC-AGI-1 del set di valutazione `0c786b71` | `bench/tasks/reasoning-arc-0c786b71` | [fchollet/ARC-AGI](https://github.com/fchollet/ARC-AGI) | `399030444e0ab0cc8b4e199870fb20b863846f34` | Apache-2.0 |
| AIME 2025 I, problemi 5 e 8 | `bench/tasks/reasoning-aime2025-*` | [AoPS wiki](https://artofproblemsolving.com/wiki/index.php/2025_AIME_I_Problems) | — | © Mathematical Association of America; citati per valutazione non commerciale |
| Dev set della fase 3: esercizi Python e JavaScript (bowling, book-store, two-bucket, react, poker, ocr-numbers, rectangles, word-search) | `bench/overthink/{python,javascript}-*` | [Aider-AI/polyglot-benchmark](https://github.com/Aider-AI/polyglot-benchmark) (da Exercism) | `7e0611e77b54e2dea774cdc0aa00cf9f7ed6144f` | MIT (Exercism) |
| Dev set della fase 3: AIME 2022–2024 (9 problemi); le soluzioni ufficiali sono anche in `results/phase3/ppl.txt` | `bench/overthink/reasoning-aime*` | [AoPS wiki](https://artofproblemsolving.com/wiki/index.php/AIME_Problems_and_Solutions); risposte da [project-numina/aimo-validation-aime](https://huggingface.co/datasets/project-numina/aimo-validation-aime) | — | © Mathematical Association of America; citati per valutazione non commerciale |
| Dev set della fase 3: MATH livello 5, split di train (4 problemi); 80 soluzioni in `results/phase3/ppl.txt` | `bench/overthink/reasoning-math-*` | [EleutherAI/hendrycks_math](https://huggingface.co/datasets/EleutherAI/hendrycks_math) (Hendrycks et al., 2021) | — | MIT |
| Fonti della fase 4 (copia locale, non committata): corsi Exercism completi python/javascript/rust/c/bash e MATH train+test | `sources/` (ripristinabile con `scripts/fetch_sources.sh`) | [exercism](https://github.com/exercism), [EleutherAI/hendrycks_math](https://huggingface.co/datasets/EleutherAI/hendrycks_math) | python `479f11b4`, javascript `e9f371a6`, rust `3ecbfa8c`, c `fd2897b3`, bash `c8fd547f`, MATH `21a56338` | MIT |

Gli esercizi Exercism vengono importati con `scripts/import_exercises.py`. Come nel benchmark di Aider, i test
disattivati vengono riattivati (`xtest` → `test` in JS, `TEST_IGNORE()` rimosso in C, `--include-ignored` in Rust) e
`.meta/example.*` viene conservato come `reference/` per validare ogni task. I task front-end e `bash-prune-snapshots` sono originali di questo
repository (PolyForm Noncommercial 1.0.0).
