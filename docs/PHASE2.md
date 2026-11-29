# Phase 2 — Inference configuration: every test, why, and what it showed

🇬🇧 English · 🇮🇹 [Italiano](PHASE2.it.md)

Status: **done** (29 Nov 2026), 10 runs. Recommended configuration: [section 4](#4-conclusion-of-phase-2-).
This page is the full lab notebook for phase 2, updated as runs finish.

The idea of phase 2 is simple. The **tests never change**: always the same 17 tasks of the phase-1 benchmark.
Only the **configuration of the model** changes (llama.cpp server flags). If the score moves, the configuration moved it.

---

## 1. The yardstick: the 17-task benchmark

Every task has an automatic check: unit tests, a compiler, a real browser, or an exact answer. Nobody — no person,
no other AI — gives a grade.

| Group | Tasks | Why it is in the benchmark |
|---|---|---|
| Front-end (5) | navbar, pricing-grid, todo-app, signup-form, data-table | The main real-world use of this model. Playwright opens the page in a real Chromium and checks behaviour (clicks, keyboard, mobile/desktop layout); axe-core checks accessibility (WCAG 2 A/AA). |
| Python (3) | forth, pov, sgf-parsing | Hard exercises from the public Aider Polyglot benchmark. |
| JavaScript (2) | alphametics, zipper | Same source. |
| Rust (2) | decimal, doubly-linked-list | Same source. The strictest language: it compiles and is correct, or nothing. |
| C (2) | react, wordy | Exercism C track, built with `-Wall -Werror`. |
| Reasoning (3) | AIME 2025 I #5 and #8, ARC-AGI-1 `0c786b71` | Pure maths and logic, no code. The answer is right or wrong. |

**How a task runs (Aider method).** The model gets the instructions and the files to complete; the tests stay
hidden, like for a real programmer. It writes the solution, the tests run. If they fail, it sees the error and gets
**one** more attempt. Hence the two numbers:

- **Pass@1** — solved on the first try: how good it is on its own;
- **Pass@2** — solved after the fix: how well it corrects itself, which is what happens in an agent like opencode.

**The tests themselves are tested.** `python3 bench/run.py --check-tasks` runs every task against its reference
solution (must pass) and against the empty stub (must fail). 17/17 valid. Without this, we could be measuring a
broken test instead of the model.

Details of the benchmark: [README.md](../README.md#the-benchmark-phase-1).

---

## 2. The configurations tested

All runs: Ornith 1.5 35B-A3B Q4_K_M, the "fast" profile (`-ncmoe 36`, context 49,152, flash attention, temp 0.6,
top-p 0.95, top-k 20), RTX 4060 8 GB + Ryzen 5 7600 + 32 GB DDR5, 24,000-token cap per reply (reasoning included).
Each phase-2 configuration runs on a dedicated `llama-server` started and stopped by
[`scripts/run_config.sh`](../scripts/run_config.sh), so the user's everyday setup is never touched:

```bash
MSG=$'\n\nTime is up. Stop thinking and write the final answer now.'
scripts/run_config.sh budget12k        --reasoning-budget 12000 --reasoning-budget-message "$MSG"
scripts/run_config.sh budget12k-kvf16  --reasoning-budget 12000 --reasoning-budget-message "$MSG" -ctk f16 -ctv f16
```

The script puts the base flags first and the experiment's flags last; llama.cpp keeps the last value, so
`-ctk q4_0 … -ctk f16` on the command line means f16.

### 2.0 Baseline — Ornith exactly as used every day (phase 1)

KV cache q4_0, no reasoning limit. **Why:** the starting point; every gain is measured against it.

**What it showed:** 5/17 pass@1, 11/17 pass@2, and the main defect: **11 of 29 attempts wrote no code at all**.
The model kept re-checking its own code line by line until it hit the 24,000-token cap (overthinking).

### 2.0b Smoke test (a few minutes)

A tiny run with `--reasoning-budget 300`. **Why:** before spending hours, check that the reasoning budget really
works on this model and that the model writes an answer after being cut off.

**What it showed:** it works, with one bug: the closing message was glued mid-word ("Since 1Time is up"). Fixed by
starting the message with two newlines (the `$'\n\n…'` above). Also checked: f16 KV fits (5.5–5.7 GB VRAM).

### 2.1 Reasoning budget 12k — 2 runs

`--reasoning-budget 12000` plus a closing message. After 12,000 reasoning tokens the server closes the thinking and
tells the model "Time is up, write the final answer". **Why:** it hits the main defect directly. If the model is
forced to deliver, every attempt has at least a chance to pass. 12,000 leaves ~12,000 tokens for the code itself.

### 2.2 Budget 12k + KV cache f16 — 2 runs

Same as 2.1, plus `-ctk f16 -ctv f16`: the context memory at full precision instead of compressed to 4 bits.
**Why:** Ornith uses full attention in only 1 layer out of 4, with 2 KV heads, so its cache is tiny (~20 KB per
token, ~1 GB at 48k in f16). q4_0 saves little memory and may degrade exactly the layers that re-read the context
(the instructions, the test output in attempt 2). The question: is full precision free, and does it help?

### Why every configuration runs twice

The model does not answer the same way twice: the same task can pass once and fail the next time. One task is worth
~6 points. A difference counts as real **only if it is larger than the difference between two runs of the same
configuration**. Without the repeat we would mistake luck for progress — and indeed the two identical 12k runs gave
13 and 10.

---

## 3. Results so far

| Configuration | Run | Pass@1 | Pass@2 | Attempts cut at 24k | Run time | Gen. speed |
|---|---|---|---|---|---|---|
| Baseline | 1 | 5/17 (29%) | 11/17 (65%) | 11 / 29 | 3.9 h | 31.6 tok/s |
| Budget 12k | 1 | 9/17 (53%) | 13/17 (76%) | 0 / 25 | 2.4 h | 34.8 tok/s |
| Budget 12k | 2 | 8/17 (47%) | 10/17 (59%) | 0 / 26 | 2.2 h | 34.6 tok/s |
| Budget 12k + KV f16 | 1 | 9/17 (53%) | 12/17 (71%) | 1 / 25 | 2.4 h | 34.7 tok/s |
| Budget 12k + KV f16 | 2 | 9/17 (53%) | 12/17 (71%) | 0 / 25 | 2.2 h | 35.2 tok/s |

Per task (`1` = pass@1, `2` = pass@2, `✗` = fail):

| Task | Baseline | 12k #1 | 12k #2 | 12k+f16 #1 | 12k+f16 #2 |
|---|---|---|---|---|---|
| c-react | 2 | 1 | ✗ | ✗ | 1 |
| c-wordy | ✗ | 1 | 1 | 1 | 1 |
| frontend-data-table | ✗ | 1 | 1 | 1 | 2 |
| frontend-navbar | 1 | 1 | 2 | 1 | 1 |
| frontend-pricing-grid | 1 | 2 | 1 | 1 | 1 |
| frontend-signup-form | 2 | 2 | 1 | 2 | 1 |
| frontend-todo-app | 2 | 1 | 2 | 1 | 2 |
| javascript-alphametics | 2 | 2 | ✗ | ✗ | 2 |
| javascript-zipper | 2 | 1 | 1 | 1 | 1 |
| python-forth | ✗ | ✗ | ✗ | ✗ | ✗ |
| python-pov | 2 | ✗ | ✗ | 2 | ✗ |
| python-sgf-parsing | ✗ | 2 | ✗ | 2 | ✗ |
| reasoning-aime2025-i-05 | 1 | 1 | 1 | 1 | 1 |
| reasoning-aime2025-i-08 | 1 | 1 | 1 | 1 | 1 |
| reasoning-arc-0c786b71 | 1 | 1 | 1 | 1 | 1 |
| rust-decimal | ✗ | ✗ | ✗ | ✗ | ✗ |
| rust-doubly-linked-list | ✗ | ✗ | ✗ | ✗ | ✗ |

Raw replies, reasoning traces, test output and final files of every attempt:
[`results/Ornith-fast__budget12k/`](../results/Ornith-fast__budget12k/) and
[`results/Ornith-fast__budget12k-kvf16/`](../results/Ornith-fast__budget12k-kvf16/).

### What the numbers say (2.1 and 2.2, four runs)

1. **The budget removes the main defect.** Attempts cut at the cap with no code went from 11 of 29 to 0 in every run.
   The only cut in the f16 run is a different case: on `rust-doubly-linked-list` the model had already closed its
   reasoning and was writing a long file when it crossed the 24,000-token total.
2. **Pass@1 clearly improves**: 9, 8, 9, 9 against 5, in all four runs. That is larger than the noise.
3. **Pass@2 is not a proven gain**: 13, 10, 12, 12 against 11 (mean 11.75). Two identical runs differ by up to
   3 tasks, so "equal or slightly better" is all we can claim.
4. **Stable strengths and weaknesses.** Reasoning 3/3 and front-end 5/5 in all four budget runs (front-end 4/5 in the baseline).
   Rust 0/2 and `python-forth` fail everywhere, now **with code that is wrong**, not with no code: that is a
   missing capability, which a budget cannot fix (phases 4–5).
5. **Speed.** The budget does not slow generation; whole runs finish ~40% sooner (13.6 → ~8.2 minutes per task)
   because no 24,000-token replies are wasted. KV f16 costs no speed (~35 tok/s, like q4_0) and ~0.2 GB of VRAM.
   Tokens/s are higher than the baseline mostly because replies are shorter (generation slows as context grows).
6. **The budget is almost always binding.** In 15–17 of ~25 attempts per run the reasoning reached 12,000 tokens and
   was closed by the message. Forced attempts pass less often (21 of 63, 33%) than spontaneous ones (26 of 38, 68%),
   but this is confounded: the hard tasks are exactly the ones that hit the budget. This is why 2.4 (other budgets) matters.
7. **KV f16 vs q4_0: no measurable difference in quality.** Pass@1 9, 9 (f16) vs 9, 8 (q4_0); pass@2 12, 12 vs 13, 10.
   f16 looks a little steadier, but two runs cannot prove it. It costs no speed and ~0.2 GB of VRAM, so it is kept:
   **budget 12k + KV f16 is the new reference configuration** for 2.3 and 2.4.

---

## 3b. Experiments 2.3 and 2.4 (28–29 Nov 2026, six runs)

All on the new reference configuration, **KV f16**, two runs each:

```bash
F="-ctk f16 -ctv f16"
scripts/run_config.sh budget6k-kvf16        --reasoning-budget 6000  --reasoning-budget-message "$MSG" $F
scripts/run_config.sh budget18k-kvf16       --reasoning-budget 18000 --reasoning-budget-message "$MSG" $F
scripts/run_config.sh budget12k-kvf16-temp1 --reasoning-budget 12000 --reasoning-budget-message "$MSG" $F --temp 1.0
```

### All configurations side by side (two runs each, KV f16 unless stated)

| Configuration | Pass@1 | Pass@2 | Attempts cut at 24k | Minutes per task | Run time | Gen. speed |
|---|---|---|---|---|---|---|
| Baseline (q4_0, no budget, 1 run) | 5 | 11 | 11 / 29 | 13.6 | 3.9 h | 31.6 tok/s |
| Budget 12k, KV q4_0 | 9 · 8 | 13 · 10 | 0 · 0 | 8.6 · 7.9 | 2.4 · 2.2 h | 34.7 tok/s |
| **Budget 12k** | **9 · 9** | **12 · 12** | 1 · 0 | 8.5 · 7.9 | 2.4 · 2.2 h | 35.0 tok/s |
| Budget 6k | 9 · 9 | 11 · 12 | 0 · 0 | 5.1 · 4.7 | 1.4 · 1.3 h | 35.2 tok/s |
| Budget 18k | 6 · 8 | 12 · 12 | 1 · 0 | 10.7 · 10.1 | 3.0 · 2.9 h | 35.3 tok/s |
| Budget 12k, temp 1.0 | 6 · 5 | 10 · 9 | 0 · 0 | 8.3 · 8.9 | 2.4 · 2.5 h | 35.3 tok/s |

Per task (`1` = pass@1, `2` = pass@2, `✗` = fail):

| Task | 6k #1 | 6k #2 | 18k #1 | 18k #2 | 12k temp 1.0 #1 | 12k temp 1.0 #2 |
|---|---|---|---|---|---|---|
| c-react | ✗ | 1 | 2 | ✗ | ✗ | ✗ |
| c-wordy | 1 | 1 | 2 | 2 | 1 | 2 |
| frontend-data-table | 2 | 1 | 2 | ✗ | ✗ | 2 |
| frontend-navbar | 1 | ✗ | 1 | 1 | 1 | ✗ |
| frontend-pricing-grid | 1 | 1 | 1 | 1 | 1 | 1 |
| frontend-signup-form | 2 | 2 | 2 | 1 | 2 | 1 |
| frontend-todo-app | 1 | 1 | 1 | 2 | 2 | 2 |
| javascript-alphametics | 1 | ✗ | ✗ | 1 | 2 | ✗ |
| javascript-zipper | 1 | 1 | 1 | 1 | 2 | 2 |
| python-forth | ✗ | ✗ | 2 | 2 | ✗ | ✗ |
| python-pov | ✗ | 2 | 2 | ✗ | ✗ | ✗ |
| python-sgf-parsing | ✗ | 2 | ✗ | 2 | ✗ | ✗ |
| reasoning-aime2025-i-05 | 1 | 1 | 1 | 1 | 1 | 1 |
| reasoning-aime2025-i-08 | 1 | 1 | 1 | 1 | 1 | 1 |
| reasoning-arc-0c786b71 | 1 | 1 | ✗ | 1 | 1 | 1 |
| rust-decimal | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ |
| rust-doubly-linked-list | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ |

Raw data: [`results/Ornith-fast__budget6k-kvf16/`](../results/Ornith-fast__budget6k-kvf16/),
[`results/Ornith-fast__budget18k-kvf16/`](../results/Ornith-fast__budget18k-kvf16/),
[`results/Ornith-fast__budget12k-kvf16-temp1/`](../results/Ornith-fast__budget12k-kvf16-temp1/).

### What the numbers say

1. **Temperature 1.0 is worse — the clearest result of phase 2.** Pass@1 6 and 5 against 9 and 9 at temp 0.6, pass@2
   10 and 9 against 12 and 12. Both runs are below every temp-0.6 run, so this is beyond the noise. The GGUF default
   (1.0) is the wrong choice for this benchmark; **keep 0.6**.
2. **A larger budget (18k) does not help.** Same pass@2 (12, 12) as 12k, fewer first-try passes (6, 8) and runs
   ~30% slower. With more room, the model goes back to long re-checking; the ARC task, always solved before, failed
   once. One cut at the 24k cap (`rust-doubly-linked-list`, while writing code after 18k of reasoning).
3. **A smaller budget (6k) costs almost nothing.** Pass@1 9, 9 like 12k, pass@2 11, 12 against 12, 12 (within the
   noise), and runs ~40% faster than 12k (~5 minutes per task, 1.4 h per run): **about 2.8× faster than the
   baseline with better results**. At 6k the budget closes almost every attempt (38 of 50).
4. **Being cut off is not, by itself, the problem.** At 6k the forced attempts pass 42% of the time (16 of 38), more
   than at 12k (33%) and 18k (28%). What fails at the cap are the hard tasks; extra thinking time does not rescue them.
5. **Stable everywhere:** reasoning (3/3 in 10 of 11 runs) and front-end (5/5 in 6 of 8 budget runs at temp 0.6, 4/5 in the other two).
   **Never solved:** both Rust tasks and `python-forth`, in all 11 runs. That is a missing capability — phases 4–5.

---

## 4. Conclusion of phase 2 ✅

**Recommended configuration** (added to the "fast" profile):

```bash
-ctk f16 -ctv f16 --temp 0.6 \
--reasoning-budget 12000 --reasoning-budget-message $'\n\nTime is up. Stop thinking and write the final answer now.'
```

The project's everyday "fast" profile now uses exactly this configuration (29 Nov 2026):
[`configs/llama-35b-fast.sh`](../configs/llama-35b-fast.sh).

- **12k** is the quality choice: best and steadiest results (pass@1 9 · 9, pass@2 12 · 12).
- **6k** is the speed choice: same pass@1, at most one task less at pass@2, ~40% faster. For interactive use in
  opencode, where waiting matters, it is a very reasonable alternative.

Compared with the baseline: pass@1 from 5 to 9 (+4 tasks, reproducible), pass@2 from 11 to 12 (within noise),
attempts with no code from 11 of 29 to ~0, runs 1.6× faster (2.8× with 6k), with the same model, the same weights
and the same VRAM.

**Criterion to move to phase 3**: truncation rate below 10% (met: 0–4%) and pass@2 at least equal to the baseline
(met). **Phase 2 is done.**

**What phase 2 did not fix**, and what phase 3 starts from: the budget treats the symptom. The model still *wants* to
reason far beyond 12,000 tokens (the budget closes ~60% of attempts), and Rust and `python-forth` fail in every
configuration. Phase 3 ([weight-space programming](weight-space-programming.md)) tries to reduce the overthinking
*inside* the model, and its baseline is now the configuration above, not phase 1.

### Known limits

- 2 runs per configuration is the minimum. Differences of 1 task (6k vs 12k at pass@2) mean nothing.
- The baseline was run once; it may have been lucky or unlucky by ±2 tasks.
- The 24,000-token reply cap stayed fixed in every run, as part of the benchmark. It slightly penalises 18k
  (6,000 tokens left for the code).
- Cosmetic issue in `summary.md`: the server note shows the closing message on separate lines, because the message
  starts with two newlines on purpose.
