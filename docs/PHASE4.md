# Phase 4 — Self-generated data: the strategy

🇬🇧 English · 🇮🇹 [Italiano](PHASE4.it.md)

Status: **in preparation** (1 Dec 2026). The sources are downloaded and pinned (§2); the tasks are imported (416
for training in `bench/phase4/`, 68 for evaluation in `bench/heldout/`, §7.2), and all
pass validation (`results/phase4/check-*.log`). Nothing has been generated yet.
Phase 5 (fine-tuning) uses this data; how is in §4–§5.

## In short

Phases 3 and 3b looked for the overthinking *inside* the model and tried to switch it off. The "keep checking"
direction exists, but useful doubt and useless doubt share it (cosine 0.84–0.93 in phase 3b): removing it removes
both. What the model lacks is not a component but a sense of **when** to stop, and that is learned from examples.

So phase 4 builds examples:

1. **Collect:** the model solves 416 tasks with automatic checks, 2–4 times each (§8), overnight; tests decide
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

- **Import:** `python3 scripts/import_exercises.py --phase4 sources` (whole Exercism tracks) and
  `python3 scripts/import_math.py sources/hendrycks-math/math.jsonl` (MATH) → `bench/phase4/` and `bench/heldout/`,
  same format as `bench/tasks/`. Validation as for the benchmark: the reference solution passes, the empty stub
  fails (`results/phase4/check.sh` → `bench/run.py --tasks-dir bench/<folder> --check-tasks`).
- **Generation:** `bench/run.py --tasks-dir bench/phase4 --samples N`: N independent samples per task
  (folders `<task>__s<k>`), each with the second attempt after the test output as in the benchmark (so the
  "error → fix" paths of §4.3.2 are collected for free). `--resume` restarts an interrupted night without redoing
  finished samples. Through `scripts/run_config.sh`: `TASKS_DIR=bench/phase4 BENCH_ARGS="--samples 2 ..."`.
- **Data:** for every attempt the run folder keeps the exact prompt (`attemptN.prompt.md`), the reasoning, the
  reply, the files and the test output. `scripts/phase4_export.py RUN_DIR...` gathers them into
  `results/phase4/*.jsonl`, one record per attempt: task, sample, prompt, reasoning, reply, passed, budget hit,
  length, completion point and `sft_ok` (the §7.1 rule). It also prints the pilot numbers. It drops nothing:
  selection happens in phase 5. Check: `python3 scripts/phase4_export.py --self-check`.
- **Pilot night first:** see §8.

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
  budget hits / shorter reasoning than phase 2, **and** on the held-out set (§7.2) a gain larger than the gap between
  two runs of the base model. Otherwise the LoRA is discarded.

## 6. Risks

- **Too easy or too hard:** few mixed tasks → few DPO pairs. The pilot measures it before the long nights.
- **Hinted traces that skip steps:** manual sample every round (§4.3).
- **Trimming a re-check that mattered:** by construction the solution never changed after the completion point,
  but the rule depends on matching code lines; checked on a sample.
- **Leaks into the exam:** overlap check in the importer; the benchmark and dev set never enter the data.

## 7. Decisions before the pilot

Three points the plan above did not cover. They must be settled before the pilot night, because they change which
data is collected or how it is measured.

### 7.1 Traces where the budget steps in

**The problem.** With the phase-2 config, in 60–68% of attempts the reasoning does not end on its own: the 12k-token
budget closes it and inserts *"Time is up. Stop thinking and write the final answer now."*. Many of these traces
then pass the tests. Trained as they are, the model sees reasoning that stops only when the interruption arrives, and
learns exactly the flaw we want to remove: keep reasoning until someone stops it.

**The rule.** A trace with a budget hit enters SFT only if its **completion point** (where the final solution was
already written in the reasoning, computed as in `scripts/mine_postsolution.py`) comes **before** the interruption.
Then it is cut there and the final answer follows straight away, without the budget message: the same trimmed trace
as §4.1. If there is no completion point, or it comes after the interruption, the trace stays in `results/` but does
not enter SFT. It can still serve in DPO as the "long" side against a shorter correct solution.

**Measured in the pilot:** how many correct traces survive the rule. If too few (under half), the collection budget
is revisited (§7.3).

### 7.2 A second evaluation set

**The problem.** The benchmark has 17 tasks: one task is about 6 percentage points and two identical phase-2 runs
differ by 1–2 tasks. A LoRA that gains 1–2 tasks cannot be told apart from noise, so phase 5 might not be able to
say whether it worked.

**The fix.** Part of the imported tasks is set aside **before** any data is collected and never enters training:
`bench/heldout/`, 68 tasks (47 code, 21 MATH), about 14% of the total.

- **Code:** the split is per *exercise*, not per task. An exercise goes to `heldout` with all its languages (about 1
  in 8, picked by a hash of its name, so reproducible). Otherwise the model could train on `rust-bowling` and be
  evaluated on `python-bowling`, which is the same problem.
- **MATH:** one problem per subject × level (7 × 3 = 21).
- The §1 rules apply here too: no overlap with the benchmark or the dev set.

Run it with `bench/run.py --tasks-dir bench/heldout`: two runs of the base model before training to measure its
noise, then the same runs for every LoRA. With 68 tasks one task is about 1.5 points, and the expected noise is far
smaller than the gain we want to see. The 17-task benchmark stays the historical reference, comparable with phases 1–3.

### 7.3 The collection budget: 6k or 12k

Measured on the phase-2 benchmark runs with `scripts/phase4_export.py` (2 runs per budget, 34 samples):

| Budget | Min/sample | Attempt-1 passes | Passing attempts | Usable (§7.1) | **Usable per hour** |
|---|---|---|---|---|---|
| 6k | 4.9 | 18/34 | 23 | 16 (70%) | **5.8** |
| 12k | 8.2 | 18/34 | 24 | 21 (88%) | 4.5 |
| 18k | 10.4 | 14/34 | 24 | 23 (96%) | 3.9 |

- The §7.1 rule discards little: at 12k it keeps 88% of passing attempts, at 6k 70%.
- **At 6k there are 30% more usable traces per hour**, and they are shorter, which is exactly what we want to teach.
- The risk: tasks that need long reasoning never yield data at 6k, so the model would learn nothing exactly where it
  is weakest.

**Decision:** the pilot compares both budgets **on the same tasks** (2 samples at 6k, 2 at 12k). If 6k keeps the
higher useful yield per hour on phase-4 exercises too, collection starts at 6k and tasks never solved at 6k are
repeated at 12k (§8, round 2).

## 8. Operational plan

**Before this plan** comes the small experiment on 20 tasks, at a 9k budget: [PHASE4S.md](PHASE4S.md). The pilot and the
full rounds wait for its result.

Estimates come from the phase-2 benchmark runs: per sample about 5.5 min (6k) or 9.4 min (12k) for a code task
including the second attempt, about 2.5 min for a MATH problem. Phase-4 exercises are on average easier than the
benchmark ones, so these are upper bounds; the pilot gives the real ones. A "night" here is about 12 GPU hours, and
the GPU is shared with other projects on this machine.

| # | Step | GPU | Estimate | Status |
|---|---|---|---|---|
| 0 | Tasks imported and validated, `--samples`, exporter | no | — | ✅ done |
| 1 | **Pilot**: `results/phase4/pilot.sh`, 27 tasks, 2 samples at 6k + 2 at 12k | yes | ~11 h, 1 night | ready |
| 2 | Decisions from the pilot (below) | no | — | |
| 3 | **Round 1**: all 416 tasks, 2 samples, at the chosen budget | yes | 56 h (6k) – 86 h (12k): 5–7 nights | |
| 4 | **Held-out baseline**: 2 runs of the base model on `bench/heldout/`, phase-2 config | yes | ~16 h, 1–2 nights | |
| 5 | **Round 2**, targeted (below) | yes | ~2–3 nights | |
| 6 | **Hinted round** (§4.3.1) on tasks never solved; needs a new `run.py` option | yes | ~1–2 nights | to write |
| 7 | SFT and DPO datasets, sample reading of ~10 trimmed and ~10 hinted traces (§5) | no | — | to write |

**The pilot** (step 1) uses 5 exercises per language and one MATH problem per subject, picked by a hash of the name.
It measures, separately for 6k and 12k: yield, mixed tasks, budget hits, attempts usable under §7.1, minutes per
sample and useful traces per hour.

**Decisions after the pilot** (step 2):

- **Round-1 budget:** 6k if the useful yield per hour is higher without losing solved tasks; otherwise 12k (§7.3).
- **Is the mix right?** If more than half the tasks are always solved, easy tasks get a single sample; if more than
  half are never solved, the hinted round (step 6) becomes the priority.
- **Real duration:** the measured minutes per sample re-estimate the calendar of steps 3–6.

**Round 2** (step 5) spends GPU only where it pays off, based on round 1:

| Round-1 outcome (2 samples) | What we do | Why |
|---|---|---|
| 2 of 2 pass | nothing | SFT examples exist already (keep the shortest) and short/long pairs |
| 1 of 2 | +2 samples | a mixed task: more right/wrong pairs for DPO |
| 0 of 2 (round 1 at 6k) | 2 samples at 12k | it may need longer reasoning |
| 0 of 2 at 12k | goes to the hinted round (step 6) | the model cannot get there alone |

The held-out baseline (step 4) can move, as long as it happens before the first LoRA is measured. It is measured with
the recommended config (phase 2, 12k budget) even if collection uses 6k, because that is how the model is really used.

While the GPU works, on the CPU in parallel: the hinted-round option, the script that builds the SFT/DPO datasets from
the jsonl, and preparing phase 5 on Ornith 9B.

Estimated total: **about 9–12 GPU nights** before phase 5. The pilot will tell how much lower it is.
