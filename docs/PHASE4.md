# Phase 4 — Self-generated data: the strategy

🇬🇧 English · 🇮🇹 [Italiano](PHASE4.it.md)

Status: **planned** (1 Dec 2026). The sources are downloaded and pinned (§2); nothing has been generated yet.
Phase 5 (fine-tuning) uses this data; how is in §4–§5.

## In short

Phases 3 and 3b looked for the overthinking *inside* the model and tried to switch it off. The "keep checking"
direction exists, but useful doubt and useless doubt share it (cosine 0.84–0.93 in phase 3b): removing it removes
both. What the model lacks is not a component but a sense of **when** to stop, and that is learned from examples.

So phase 4 builds examples:

1. **Collect:** the model solves ~450–500 tasks with automatic checks, 4 times each, overnight; tests decide
   which attempts are right.
2. **Select:** keep the right attempts, preferring the short ones, and cut the useless re-checks after the point
   where the solution was already complete (the rule from phase 3b, `scripts/mine_postsolution.py`).
3. **Go beyond its own successes:** for tasks it fails, give it a hint or the test errors, keep what then works,
   and train on it without the hint (§4.3).

Phase 5 trains a LoRA on these examples and measures it on the **same benchmark**, which never enters the data.

## 1. Rules

- **Never the exam.** No task may overlap `bench/tasks/` (benchmark) or `bench/overthink/` (dev set). The importer
  checks it by name and by content hash, and refuses the task otherwise.
- **Automatic check only.** Every task has tests (code) or an exact integer answer (math). Nothing is graded by hand
  or by another model.
- **Not too easy.** Exercism difficulty ≥ 3, MATH levels 3–5. A task the model always passes or always fails
  teaches little; the pilot (§3) measures the mix.
- **Everything kept.** As in every phase, all attempts, including the worst, go in `results/`.

## 2. Sources (downloaded and pinned)

All in `sources/` (~105 MB, **not committed**: third-party files). `scripts/fetch_sources.sh` restores exactly the
same files from the pinned commits if the folder is lost; it checks each commit after download.

| Source | Local folder | Pinned version | What it has | Usable for phase 4 | License |
|---|---|---|---|---|---|
| [exercism/python](https://github.com/exercism/python) | `sources/exercism-python` | `479f11b44b02` | 142 exercises with tests and reference solution | 69 with difficulty ≥ 3 | MIT |
| [exercism/javascript](https://github.com/exercism/javascript) | `sources/exercism-javascript` | `e9f371a689e9` | 140 | 105 | MIT |
| [exercism/rust](https://github.com/exercism/rust) | `sources/exercism-rust` | `3ecbfa8c936c` | 106 | 78 | MIT |
| [exercism/c](https://github.com/exercism/c) | `sources/exercism-c` | `fd2897b35350` | 85 | 67 | MIT |
| [Aider-AI/polyglot-benchmark](https://github.com/Aider-AI/polyglot-benchmark) | `sources/polyglot-benchmark` | `7e0611e77b54` | the hardest Exercism subset; source of the benchmark and dev set | only to check overlaps | MIT |
| [EleutherAI/hendrycks_math](https://huggingface.co/datasets/EleutherAI/hendrycks_math) (MATH, Hendrycks et al. 2021) | `sources/hendrycks-math` | `21a5633873b6` | 7,500 train + 5,000 test problems with worked solutions | 3,382 train problems of levels 3–5 with an integer answer | MIT |

Counts of usable exercises are from each track's `config.json` (deprecated ones excluded), before removing the ~17
already in the benchmark or dev set. `sources/hendrycks-math/math.jsonl` is the same data as one JSON line per
problem (converted once with pyarrow, so the import needs no extra library).

**Planned selection:** ~300 code tasks (all usable Exercism exercises) + 150–200 MATH train problems, balanced
across subjects and levels. The MATH **test** split is never used for training.

**Why not tasks written by us (for now):** a mistake in a test written here would teach the model a wrong answer,
while Exercism tests are checked by thousands of users. Original tasks for the Next.js / Tailwind v4 / R3F stack
come later, only once the pipeline works, because reliable tests for UI work are expensive to write.

## 3. Collection

- **Import:** `scripts/import_exercises.py` extended to whole tracks → `bench/phase4/` (same format as
  `bench/tasks/`), plus an importer for MATH problems. Validation as for the benchmark: the reference solution
  passes, the empty stub fails (`bench/run.py --tasks-dir bench/phase4 --check-tasks`).
- **Generation:** `bench/run.py --tasks-dir bench/phase4` with the phase-2 config (KV f16, temp 0.6, 12k budget),
  N = 4 attempts per task, `--resume` so a night can stop and continue.
- **Data:** one record per attempt in `results/phase4/*.jsonl`: task, prompt, reasoning, answer, passed, length,
  budget hit, completion point.
- **Pilot night first:** 30–40 tasks. It measures the **yield** (tasks with ≥ 1 pass), the **mixed tasks** (≥ 1 pass
  and ≥ 1 fail: the only ones that give right/wrong pairs) and minutes per task, so we know how many nights the
  full collection takes (estimate: ~85 tasks/night, 4–6 nights).

## 4. How the model learns from the data (phase 5)

### 4.1 Imitate its own best work (SFT with rejection sampling)

Train only on attempts that pass, preferring the shortest. Add **trimmed traces**: the reasoning up to the
completion point, then the final answer straight away. The re-checks before that point (which contain all the useful
ones) stay; those after it (useless by construction) go. In phase 3b they were 24% of the reasoning of passing
attempts.

### 4.2 This one, not that one (DPO)

Pairs on the same task:
- **pass vs fail**: what to avoid;
- **short pass vs long pass**: both right, the one that stops sooner is preferred.

Phase 3/3b removed doubt everywhere. Here the model sees doubt kept before the solution and removed after it, so it
can learn the difference in *timing*.

### 4.3 Beyond its own successes

Learning only from successes makes the model more efficient at what it can already do, not better at what it
cannot. Four ways around it, cheapest first:

1. **Hints, then train without them (rationalization, as in STaR, Zelikman et al. 2022).** For a failed task, show
   the model the reference solution (Exercism `.meta/example.*`, MATH worked solution) or a partial hint and ask
   for the reasoning that reaches it. If the result passes, train on it **with the hint removed**. Free, local,
   all the material is already in `sources/`.
2. **Learn from errors with the tests.** After a failure, show the failing test output and let the model repair the
   code (what attempt 2 of the benchmark already does). Successful "mistake → read the error → fix" traces become
   data: it learns to check against evidence instead of doubting in the void.
3. **Repeat in rounds (expert iteration).** After each training, collect again: the model now solves some tasks
   it failed before, and those become new examples. Each round moves its limit a bit further.
4. **A stronger teacher (only if needed).** A larger model solves what Ornith fails; tests filter it; Ornith learns
   from it. The teacher's license must allow training on its outputs (many MIT/Apache open models do; many
   commercial APIs forbid it). Prefer a teacher of the same family and its shortest answers, or the small model
   struggles to imitate it.

Reinforcement learning with the tests as reward (GRPO-style) is the strongest option and the most expensive (many
rented GPU hours): last step, only if 1–3 work.

**Plan:** 1 + 2 + 3 from the start; 4 only for a group of tasks still failed after two rounds.

**Watch-out for hinted examples:** knowing where to arrive makes reasoning short, but it may also jump to the answer
"from nowhere". Every round, read a sample of ~10 hinted traces and reject any that quote the solution without
deriving it; otherwise the model learns to skip steps, not to reason better.

### 4.4 Mechanics

- A **LoRA** (a few tens of MB on top of the model, the same mechanism as `--lora-scaled` in phase 3b): removable,
  the original model is untouched.
- 8 GB of VRAM cannot train the 35B. First the whole pipeline **locally on Ornith 9B**; if it works, a rented
  48–80 GB GPU for a few hours for the 35B; the LoRA is converted to GGUF and loaded locally.

## 5. Gates and success criterion

- **Before phase 5:** ≥ 300 tasks with at least one passing attempt, ≥ 100 DPO pairs, a sample of ~10 trimmed and
  ~10 hinted traces read and judged sound.
- **Success of a trained LoRA:** on the benchmark (2 runs), pass@2 ≥ 12 and pass@1 ≥ 9 (phase 2 level) **and** fewer
  budget hits / shorter reasoning than phase 2. Otherwise the LoRA is discarded.

## 6. Risks

- **Too easy or too hard:** few mixed tasks → few DPO pairs. The pilot measures it before the long nights.
- **Hinted traces that skip steps:** manual sample every round (§4.3).
- **Trimming a re-check that mattered:** by construction the solution never changed after the completion point,
  but the rule depends on matching code lines; checked on a sample.
- **Leaks into the exam:** overlap check in the importer; the benchmark and dev set never enter the data.
