# Phase 4 — training tasks (never in the benchmark)

Tasks the model solves N times overnight to produce training data (see docs/ROADMAP.md, phase 4).
Same format as `bench/tasks/` (`task.json` + `instructions.md` + workspace/reference).
Nothing here may overlap `bench/tasks/` (exam) or `bench/overthink/` (dev set): the importer checks it.

Planned sources (all MIT):
- Exercism practice exercises, full tracks python / javascript / rust / c, difficulty >= 3 (~300 after removing overlaps).
- MATH (EleutherAI/hendrycks_math), train split, levels 3–5, integer answers (~150–200).

Held-out evaluation tasks (never trained on) live in `bench/heldout/`; see docs/PHASE4.md §7.2.

---

# Fase 4 — task di addestramento (mai nel benchmark)

Task che il modello risolve N volte di notte per produrre dati di addestramento (vedi docs/ROADMAP.it.md, fase 4).
Stesso formato di `bench/tasks/`. Nessun task può sovrapporsi a `bench/tasks/` (esame) o `bench/overthink/` (dev set).

Fonti previste (tutte MIT): esercizi Exercism completi (python / javascript / rust / c, difficoltà >= 3, ~300)
e MATH train, livelli 3–5, risposte intere (~150–200).

I task di valutazione separati (mai usati per addestrare) sono in `bench/heldout/`; vedi docs/PHASE4.it.md §7.2.
