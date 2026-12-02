# Roadmap: the project phases

🇬🇧 English · 🇮🇹 [Italiano](ROADMAP.it.md)

Goal: bring **Ornith 1.5 35B-A3B** (MoE, ~3B active parameters per token) to the level of **Qwen3.8 27B** (dense)
on coding, front-end and reasoning, **without losing its speed** on home hardware
(RTX 4060 8 GB, Ryzen 5 7600, 32 GB DDR5).

Rules for every phase:

1. **Change one thing at a time** and measure it with the same benchmark (`bench/run.py`).
2. **Objective checks only**: tests, compilers, Playwright, axe-core, exact answers. No LLM acts as a judge,
   so the model cannot learn to please a judge instead of solving the task.
3. **Every result goes into `results/`** with replies, reasoning and test output, even when things get worse.
4. **Autonomous, not independent**: the loop runs by itself, but a person decides what to run and checks the results.

| Phase | What | Cost | Status |
|---|---|---|---|
| 1 | Baseline benchmark (17 tasks) | — | ✅ done |
| 2 | Inference config: reasoning budget, KV cache, sampling | hours | ✅ done |
| 3 | Steering and weight editing (*weight-space programming*) against overthinking | days | ✅ done (negative) |
| 4 | Self-generated data: best-of-N filtered by tests | nights of compute | ▶ [small experiment](PHASE4S.md) running |
| 5 | Fine-tuning: rejection-sampling SFT, then DPO | rented GPU | planned |

---

## Phase 1 — Baseline benchmark ✅

17 automatically checked tasks, almost all public. The method follows Aider Polyglot: the model sees the
instructions and the files to edit (tests stay hidden); if the tests fail it sees the output and gets **one** more attempt.

Result (27–28 Nov 2026, "fast" profile, Q4_K_M, KV q4_0, temp 0.6): **5/17 on the first attempt, 11/17 after the second**.

| Category | Pass@1 | Pass@2 |
|---|---|---|
| Reasoning (3) | 3 | 3 |
| Front-end (5) | 2 | 4 |
| JavaScript (2) | 0 | 2 |
| C (2) | 0 | 1 |
| Python (3) | 0 | 1 |
| Rust (2) | 0 | 0 |

**Main diagnosis: overthinking.** 11 of 28 attempts hit the 24,000-token cap while the model was still reasoning,
with no code written. These are not true loops: the model runs its own code by hand, line by line, finds a bug,
rewrites the draft and never delivers (about 25% of the lines are repeated). When it does answer, it is often
nearly right and fixes itself well from the test output (from 5 to 11 solved tasks).

Every later phase starts from this diagnosis.

---

## Phase 2 — Inference config ✅

Full lab notebook, with every run, why it was done and its results: [`PHASE2.md`](PHASE2.md).

**Is it worth doing?** Yes, and it comes first. It costs a few hours, does not touch the model, can be undone with a
flag, and targets the main defect directly: 11 of 28 attempts produced no answer at all. Every attempt that gets to
write code has a chance to pass. Runs also get shorter, so we can repeat them and measure the noise, which we
cannot do yet with a single run.

Experiments, one at a time, in this order:

| # | Change | llama.cpp flags | Why |
|---|---|---|---|
| 2.1 | Reasoning budget + closing message | `--reasoning-budget 12000 --reasoning-budget-message "Time is up. Write the final files now."` | Thinking is force-closed and the model must deliver. Targets the main defect. |
| 2.2 | More precise KV cache | `-ctk f16 -ctv f16` (or `q8_0`) | Ornith has full attention in 1 layer out of 4: the cache takes only ~1 GB at 48k tokens in f16, so q4_0 saves little and degrades exactly the layers that read the context. |
| 2.3 | Temperature | `--temp 1.0` vs `0.6` | The GGUF declares 1.0 as default; 0.6 is the value recommended for Qwen. Measure it, don't guess. |
| 2.4 | Different budgets | 6000 / 12000 / 18000 | Find the point where the model delivers without losing quality. |

Metrics for each configuration:

- pass@1 and pass@2 on the 17 tasks;
- **truncation rate**: attempts that ended at the cap with no code (11/28 today);
- average tokens and seconds per task.

**Noise.** One task is worth about 6 percentage points. Each configuration runs **at least twice**, and a change
counts as an improvement only if it beats the difference between two runs of the same configuration.

**What it does not fix.** The budget treats the symptom (no delivery), not the cause (the model does not know when
to stop). It may also hurt tasks where long reasoning was actually needed. That is why phase 3 exists.

**Criterion to move on:** truncation rate below 10% and pass@2 at least equal to the baseline.

---

## Phase 3 — Steering and weight editing against overthinking

Inspired by *Sparks of Weight-Space Programming* (MIT CSAIL, November 2026), where a frontier LLM removed the
reasoning loops of Qwen3.5-0.8B by editing 0.016% of its weights, without gradients. The full analysis, with the
reasons it may or may not work and the role of **Claude Opus 5.5** as the "weight programmer", is in
[`weight-space-programming.md`](weight-space-programming.md).

In short, three steps from most reversible to most invasive:

1. **Runtime control vector** (no weights changed). llama.cpp already applies control vectors to Ornith's
   architecture (`build_cvec` in `src/models/qwen35moe.cpp`) and ships `llama-cvector-generator`. We compute the
   "keep checking" direction by comparing the activations of truncated reasoning with those of short, successful
   reasoning collected in phase 1, and subtract it with `--control-vector-scaled <file> -<scale>`.
2. **Directional ablation in the weights**: if steering works, "bake" into the weights the projection that removes
   the direction (`W ← W − d·dᵀ·W`) on the output matrices of the chosen layers, starting from the original BF16
   weights, then re-quantize to Q4_K_M with the same imatrix.
3. **More targeted edits** (single experts or heads), only if the first two show a clear signal.

**Criterion to move on** (revised: phase 2 already has ~0 truncations): fewer **budget hits** (attempts in which
the 12k budget had to close the reasoning) than phase 2, **with no** drop in pass@2 and no regressions on the
reasoning tasks, and a random vector of the same norm must not give the same effect.

**Status: done, negative result** (1 Dec 2026). Step 1 was done as a "deliver" direction added with a positive scale
(same idea, opposite sign). It cuts budget hits from 60–68% to 11% but pass@2 drops from 12 to 8.5; at 0.015 accuracy
holds but a 6k budget is faster. The criterion is not met; steps 2–3 are not done. Lab notebook: [`PHASE3.md`](PHASE3.md).

**Phase 3b: done, negative result** (2 Dec 2026). Step 2 in a narrower form: remove from the weights (rank-1 LoRA on
the top 50 components) only the urge to re-check *after* the solution is complete. It cuts the hesitation words by a
third, but the model re-checks just as often in other words: budget hits unchanged (57–67%), pass@2 11–12, runs
slightly slower. Useful and useless doubt share almost the same direction (cosine 0.84–0.93). Lab notebook:
[`PHASE3B.md`](PHASE3B.md).

---

## Phase 4 — Self-generated data

The model generates **N solutions** (for example 4) for many tasks with tests, overnight. The tests filter them.
We keep:

- solutions that pass, preferring those with the **shortest** reasoning (to teach it to deliver sooner);
- *pass / fail* pairs on the same task, used for DPO.

We need **at least 300–500 tasks** with tests that are not in the benchmark, otherwise we would be training on the
exam. Sources: Exercism exercises not used in the benchmark, generated and verified tasks, real projects in the
Next.js / Tailwind v4 / R3F stack. Plan and GPU estimates (about 9–12 nights, pilot first): [`PHASE4.md`](PHASE4.md) §8.

Strategy, sources (downloaded and pinned) and how the model also learns beyond its own successes: [`PHASE4.md`](PHASE4.md).

---

## Phase 5 — Fine-tuning

1. **Rejection-sampling SFT** (QLoRA) on the filtered solutions from phase 4.
2. **DPO** on the pass/fail pairs.

Training a 35B model does not fit in 8 GB of VRAM. The realistic plan: data generation, filtering and evaluation run
locally; training runs on a rented 48–80 GB GPU for a few hours; the LoRA is converted to GGUF and loaded locally
with `--lora`. The whole pipeline is first tried **locally on Ornith 9B**, which fits in 8 GB, to check that the
method works before spending money.

Every trained model is re-measured with the **same benchmark** as phase 1, which never enters the training data.
