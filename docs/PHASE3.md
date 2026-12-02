# Phase 3 — Steering against overthinking: every test, why, and what it showed

🇬🇧 English · 🇮🇹 [Italiano](PHASE3.it.md)

Status: **closed, negative result** (1 Dec 2026). The direction exists and controls when the model stops, but on the
benchmark the reasoning it removes was useful: accuracy drops; a weak enough vector keeps the accuracy but is no
better than a shorter reasoning budget. The control vector does **not** go into the recommended
configuration; stage D is not done. See §8.
Background and reasons: [weight-space-programming.md](weight-space-programming.md).

## In short

Ornith reasons well but does not know when to stop: it finds the answer and then keeps writing "Wait… Actually,
let me double-check…". Phase 2 fixed this from the outside with a reasoning budget (after 12,000 tokens the server
says "Time is up"). Phase 3 looks for the "keep checking vs deliver" **direction** inside the model's activations
(2,048 numbers per token, per layer) and pushes the model a little towards "deliver" while it runs
(`--control-vector`): no training, no change to the model file, a flag that can be removed.

The steps: (1) 200 real crossroads from old traces, each with a "deliver" and a "re-check" ending; (2) the mean
difference of the activations is the direction; (3) a cheap probe (stage A), a dev set of 21 problems not in the
benchmark (stage B), and only then the benchmark (stage C); (4) optionally, the same change written into the weights
(stage D).

The question: after phase 2, the reasoning budget still has to close the reasoning in 60–68% of the attempts.
The model still *wants* to re-check far beyond 12,000 tokens. Can we lower that urge **inside the model**, with a
direction in its activations, without losing quality?

---

## 1. What changed compared with the roadmap

**The success metric.** The roadmap said "fewer truncations than phase 2", but phase 2 already has ~0 truncations.
The metric of phase 3 is the **budget-hit rate**: the share of attempts in which the server had to close the
reasoning (the closing message "Time is up" appears in the trace). Phase-2 reference (budget 12k, KV f16):
**17/25 (68%) and 15/25 (60%)** in its two runs. `scripts/phase3_stats.py` computes it for any run.

Guardrails: mean pass@2 ≥ 12 over 2 runs, pass@1 ≥ 9, reasoning 3/3 in both runs, same speed, and a random
vector of the same norm must **not** give the same effect.

**A funnel instead of a grid of benchmark runs.** A benchmark run costs 2–4 hours, so every configuration first goes
through cheap stages:

| Stage | What it measures | Cost per configuration | Data |
|---|---|---|---|
| A — probe | Probability that the next word is a hesitation ("Wait", "Actually"…) at real decision points + perplexity on human-written text | ~6 min | held-out decision points |
| B — dev set | Budget-hit rate, reasoning length, accuracy, in real generation | ~1.5 h | 21 tasks **not** in the benchmark |
| C — benchmark | pass@1 / pass@2 on the 17 tasks, 2 runs | ~4.5 h | the usual benchmark |

**Scale and layers are chosen on the dev set, never on the benchmark**, otherwise we would tune on the 17 tasks.

## 2. The dev set (`bench/overthink/`, 21 tasks)

- 13 reasoning tasks with an exact answer: 9 AIME problems from 2022–2024 (not 2025, which is in the benchmark) and
  4 MATH Level 5 problems (train split).
- 8 coding tasks from the Aider Polyglot benchmark not used in the benchmark: Python `bowling`, `book-store`,
  `two-bucket`, `react`; JavaScript `poker`, `ocr-numbers`, `rectangles`, `word-search`.
  Imported with `python3 scripts/import_exercises.py <polyglot checkout> - --dev`.
- `python3 bench/run.py --tasks-dir bench/overthink --check-tasks` → 21/21 valid (`ledger` was dropped: it is a
  refactoring exercise and its stub already passes the tests).

## 3. The direction

**Contrast pairs** (`scripts/mine_contrast.py`). In the phase 1–2 reasoning traces, a *decision point* is a paragraph
break followed either by a re-check ("Wait", "Actually", "Let me double-check": 9,879 found) or by a delivery
("Now let me write the final code", "I'm confident": 756 found). Each pair has **the same prefix** (head of the task
prompt + the ~1,800 characters of reasoning before a decision point) and differs only in the continuation:

- positive: a real delivery sentence (`Let me write the final files.`);
- negative: a real re-check opening, cut to the same number of tokens (`Let me reconsider. Actually,`).

`llama-cvector-generator` drops the rows where the two sides are identical, so only the continuation counts.
Positive = delivery, so a positive scale pushes towards delivering. 200 pairs from 11 tasks; 6 tasks
(`python-pov`, `javascript-zipper`, `c-wordy`, `frontend-navbar`, `reasoning-aime2025-i-08`, `rust-decimal`) are held
out and give the 120 decision points of the probe.

Two things found while building the pairs:

- **Even "delivery" paragraphs turn back to re-checking** within one sentence ("This looks good. Let me double check
  …"). That is why the positive side is only the first sentence.
- **The whole pair must fit in one micro-batch** (`-ub 1024`): with `-ub 512` the generator silently saves nothing
  and stops on an assert; with `-ub 4096` the compute buffer does not fit in 8 GB.

**Computing it** (`--method mean`, ~10 minutes for 200 pairs):
```bash
llama-cvector-generator -m Ornith-1.5-35B-A3B-Q4_K_M.gguf -ngl 99 -ncmoe 40 -c 1024 -b 1024 -ub 1024 -t 6 \
  --positive-file results/phase3/pairs/pos-all.txt --negative-file results/phase3/pairs/neg-all.txt \
  --method mean -o results/phase3/vectors/deliver-mean-all.gguf
```

**Is it stable?** Computed separately on two halves of the pairs (different tasks), the two directions have a cosine
similarity of 0.96–0.98 in every layer. No single channel dominates (the top 10 of 2,048 hold 15–24% of the norm).
High stability alone does not prove it is a *behaviour*: part of it can be the different words. The probe and the
random control answer that.

Note: `llama-cvector-generator` normalises every layer's direction to length 1, so the scale is an absolute size in
the residual stream.

## 4. Stage A — the probe

`scripts/phase3_probe.py` sends each of the 120 held-out decision points to the server and reads the probability of
the next token: hesitation (Wait, Actually, Hmm, Hold, But) versus delivery (Now, Okay, OK, So, Final, This). Then
`llama-perplexity` on 44k tokens of human-written text (reference solutions of the dev set, official AIME and MATH
solutions) checks that the model is not damaged. One configuration costs ~6 minutes, with `RUN=probe` in
`scripts/run_config.sh`.

**Sweep 1 — the order of magnitude.** Scales 2, 4, 8, 16 on layers 10–25: the model breaks at every one (perplexity
from 1.5 to 78,000 and more; no answer at all). Ornith's residual stream is small: useful scales are below 0.1.

**Sweep 3 — layers × scales** (perplexity on human-written text only):

| Configuration | P(hesitation) | P(delivery) | Perplexity |
|---|---|---|---|
| No vector (baseline) | 0.334 | 0.141 | 1.951 |
| **Random**, layers 10–25, scale 0.05 | 0.329 | 0.140 | 1.957 |
| **Random**, layers 1–39, scale 0.04 | 0.341 | 0.137 | 1.958 |
| Layers 10–25, scale 0.03 | 0.263 | 0.163 | 1.954 (+0.2%) |
| **Layers 10–25, scale 0.05** | **0.206** | **0.183** | **1.981 (+1.5%)** |
| Layers 10–25, scale 0.07 | 0.150 | 0.202 | 2.015 (+3.3%) |
| Layers 20–35, scale 0.05 | 0.237 | 0.175 | 1.966 (+0.8%) |
| Layers 20–35, scale 0.1 | 0.150 | 0.214 | 2.031 (+4.1%) |
| Layers 1–12, scale 0.05 | 0.250 | 0.173 | 1.967 (+0.8%) |
| Layers 1–12, scale 0.1 | 0.077 | 0.247 | 2.195 (+12.5%) |
| Layers 1–39, scale 0.02 | 0.244 | 0.182 | 1.962 (+0.6%) |
| Layers 1–39, scale 0.04 | 0.137 | 0.231 | 2.015 (+3.3%) |

What it says:

1. **The direction is specific.** Random vectors of the same norm change nothing (0.329 and 0.341 against 0.334).
   The real direction lowers the probability of a hesitation by 38% at scale 0.05 on layers 10–25.
2. **The effect grows smoothly with the scale**, and so does the damage. The middle layers give the best ratio
   between effect and perplexity; the first layers at 0.1 damage the model (+12.5%).
3. **This measures one word, not the behaviour.** Whether the model then delivers sooner *and* stays right is the job
   of stage B.

Raw data: [`results/phase3/probe/`](../results/phase3/probe/) (a first sweep 2, with perplexity also measured on the
model's own traces, is in `ppl-v1/`: that measure was dropped because the traces are full of the very "Wait" the
vector suppresses).

## 5. Stage B — the dev set

Candidates: layers 10–25 at 0.05 and 0.07, layers 1–39 at 0.04, plus the baseline and a random vector at
the strongest scale (layers 10–25, 0.07). All with the phase-2 reference configuration (KV f16, budget 12k, temp 0.6).
Script: [`results/phase3/stageB.sh`](../results/phase3/stageB.sh).

**Round 1** (one run per configuration, 30 Nov 2026):

| Configuration | pass@1 | pass@2 | Budget hits | Avg reasoning (chars) | Avg completion tokens | Min/task |
|---|---|---|---|---|---|---|
| No vector (baseline) | 14/21 | 15/21 | **12/27 (44%)** | 19,697 | 7,807 | 4.7 |
| Layers 10–25, scale 0.05 | 11/21 | 14/21 | **4/28 (14%)** | 11,725 | 5,330 | 3.4 |
| Layers 10–25, scale 0.07 | 10/21 | 13/21 | 6/29 (21%) | 8,514 | 4,788 | 3.2 |
| Layers 1–39, scale 0.04 | 12/21 | 13/21 | 6/27 (22%) | 9,025 | 4,921 | 3.0 |
| **Random**, layers 10–25, scale 0.07 | 15/21 | 18/21 | 8/27 (30%) | 15,611 | 6,372 | 3.9 |

What it says:

1. **The real direction shortens the reasoning a lot**: −40% to −57% characters, −28% to −36% time per task, and the
   budget closes the reasoning 3 times less often at scale 0.05.
2. **Stronger is not better.** Scale 0.07 and layers 1–39 cut the reasoning further but not the budget hits, and lose
   more problems. Layers 10–25 at 0.05 is the best candidate.
3. **The random vector also lowers the budget hits** (44% → 30%), with a much smaller cut in length (−21%) and the best
   accuracy of all (18/21). So one run of 21 tasks is noisy: the random run beats the baseline by 3 problems on pass@2,
   which no one expects from a random vector. Differences of 1–3 problems between single runs are not evidence.
4. Two AIME problems were lost by the candidate and solved by the baseline (`aime2023-i-04`, `aime2023-ii-06`); in the
   first the candidate answered after 3.2k tokens against 5.3k.

**Round 2** ([`stageB2.sh`](../results/phase3/stageB2.sh)): a second run of the baseline and of the candidate, and the
random vector at the **same** scale as the candidate (0.05), to separate the effect of the direction from that of any
perturbation of the same size. Run after stage C, which was brought forward.

| Configuration | Run | pass@1 | pass@2 | Budget hits | Avg reasoning (chars) | Min/task |
|---|---|---|---|---|---|---|
| No vector | 1 | 14/21 | 15/21 | 12/27 (44%) | 19,697 | 4.7 |
| No vector | 2 | 14/21 | 16/21 | 10/26 (38%) | 18,386 | 4.1 |
| Layers 10–25, 0.05 | 1 | 11/21 | 14/21 | 4/28 (14%) | 11,725 | 3.4 |
| Layers 10–25, 0.05 | 2 | 13/21 | 13/21 | 4/28 (14%) | 10,972 | 3.2 |
| Random, layers 10–25, 0.05 | 1 | 14/21 | 18/21 | 8/27 (30%) | 16,819 | 4.1 |
| Random, layers 10–25, 0.07 | 1 | 15/21 | 18/21 | 8/27 (30%) | 15,611 | 3.9 |

What the two rounds say together:

1. **The effect belongs to the direction.** At the same scale the real vector halves the budget hits of the random one
   (14% against 30%, twice in a row) and cuts the reasoning much more (−41% against −11%).
2. **A random perturbation is not harmless noise either**: it lowers budget hits a little (41% → 30%) and, in these
   runs, does not hurt accuracy (18/21 twice).
3. **The real direction costs accuracy**: pass@2 14 and 13 against 15 and 16 for the baseline. It was a warning that
   the noise of single runs made easy to dismiss; the benchmark confirmed it.

## 6. Stage C — the benchmark

The candidate (layers 10–25, scale 0.05) on the 17 benchmark tasks, 2 runs, with the phase-2 reference configuration.
It is compared with the two existing phase-2 runs (`results/Ornith-fast__budget12k-kvf16/`: pass@1 9 and 9, pass@2 12
and 12, budget hits 17/25 and 15/25), same llama.cpp build. Script: [`stageC.sh`](../results/phase3/stageC.sh).

Success means: budget hits lower by more than the gap between two identical runs, mean pass@2 ≥ 12, pass@1 ≥ 9,
reasoning 3/3 in both runs.

| Configuration | Run | pass@1 | pass@2 | Budget hits | Avg reasoning (chars) | Min/task |
|---|---|---|---|---|---|---|
| Phase 2, no vector | A | 9/17 | 12/17 | 17/25 (68%) | 34,175 | 8.5 |
| Phase 2, no vector | B | 9/17 | 12/17 | 15/25 (60%) | 32,834 | 7.9 |
| **Layers 10–25, 0.05** | 1 | 6/17 | 7/17 | 3/27 (11%) | 12,839 | 4.6 |
| **Layers 10–25, 0.05** | 2 | 8/17 | 10/17 | 3/26 (12%) | 15,866 | 4.8 |
| **Layers 10–25, 0.03** | 1 | 6/17 | 8/17 | 11/28 (39%) | 23,183 | 6.8 |
| **Layers 10–25, 0.03** | 2 | 8/17 | 9/17 | 6/26 (23%) | 19,988 | 5.5 |

Scale 0.03 was added after the 0.05 runs, to see whether a weaker push keeps part of the speed without the loss. It was
fixed in advance from stage A (one value, not tuned on these results).

What it says:

1. **Both scales fail the criterion.** Mean pass@2 is 8.5 for both, against 12 (phase 2 gave pass@2 12 and pass@1 9
   in every repeat). The loss is larger than the gap between identical runs.
2. **The vector does what it was built for**: budget hits from 60–68% to 11–12% (0.05) or 23–39% (0.03), runs 1.4–1.8×
   faster.
3. **Weaker is not proportionally safer.** 0.03 removes half as much reasoning but loses as many problems as 0.05.
   The losses are spread out, on tasks phase 2 solved in both runs: `c-wordy` (lost in both 0.03 runs),
   `frontend-todo-app` (0.03), `javascript-zipper`, `frontend-data-table`, `frontend-signup-form` and the ARC task
   (0.05). `python-pov` and `python-sgf-parsing`, solved once each in phase 2, are never solved with the vector.
   Several wrong attempts stop after a few hundred or a few thousand tokens.
4. At 0.05 the ARC task was lost once (reasoning 2/3), which breaks another guardrail.

**Extra checks** ([`stageC3.sh`](../results/phase3/stageC3.sh), 1 Dec 2026): a random vector on the benchmark (the dev
set alone could not tell whether *any* push hurts the harder tasks) and a weaker real vector, 0.015.

| Configuration | Run | pass@1 | pass@2 | Budget hits | Avg reasoning (chars) | Min/task |
|---|---|---|---|---|---|---|
| **Random**, layers 10–25, 0.03 | 1 | 7/17 | 11/17 | 13/27 (48%) | 29,774 | 7.7 |
| **Layers 10–25, 0.015** | 1 | 8/17 | 13/17 | 8/26 (31%) | 23,051 | 6.4 |
| **Layers 10–25, 0.015** | 2 | 9/17 | 11/17 | 10/25 (40%) | 28,071 | 7.1 |
| *Phase 2, budget 6k, no vector* | A · B | 9 · 9 | 11 · 12 | 76% · 76% | 17,301 · 17,369 | 5.1 · 4.7 |

5. **The random vector costs at most 1 task** (pass@2 11) and barely shortens the reasoning (−11%): the losses at 0.03
   and 0.05 (pass@2 8.5) come from the direction, not from pushing the activations as such.
6. **At 0.015 the accuracy holds**: pass@2 13 and 11 (mean 12, as in phase 2), pass@1 8 and 9 (mean 8.5, half a task
   below the guardrail), reasoning 3/3. Budget hits fall from 64% to 35% and runs are ~18% faster.
7. **But a shorter budget does the same, more simply.** Phase 2 with a 6k budget gives pass@2 11.5, pass@1 9 and is
   ~40% faster than the 12k reference, with no vector. The weak vector sits between the two budgets on both accuracy
   and speed: it adds nothing that the budget flag does not already give.

*Raw runs: `results/Ornith-fast__p3-cvec-mid-s0.05/`, `results/Ornith-fast__p3-cvec-mid-s0.03/`.*

## 7. How this relates to the MIT article

Phase 3 started from *Sparks of Weight-Space Programming* (Takehi, Teoh, Zhang, Khattab, MIT CSAIL, November 2026;
a blog post, not peer-reviewed). Full analysis in [weight-space-programming.md](weight-space-programming.md).

| | MIT (Qwen3.5-0.8B) | Here (Ornith 1.5 35B-A3B) |
|---|---|---|
| Defect | Loops: 93% of answers at the token limit | Over-checking: the budget closes the reasoning in 60–68% of attempts |
| Family | Qwen3.5, dense | Qwen3.5 MoE, same hybrid attention |
| Hypothesis | The defect lives in one direction of the activations | Same: a "deliver vs re-check" direction |
| Where | MLPs of layers 15 and 19 | Best on layers 10–25 |
| Training | None (no gradients) | None (mean differences and arithmetic) |
| Negative control | Gemma 3 270M, which lacks the defect: no gain | A random vector of the same norm must not give the same effect |
| Thesis | Removing an obstacle reveals an ability already there | Ornith can already solve the tasks; we only want it to stop sooner |

The differences: at MIT another LLM read the weights and found the direction itself; here it is extracted with a
standard method (contrast pairs + `llama-cvector-generator`, as Arditi et al. 2024 did for refusal). MIT **subtracts**
the direction from the weights for good; here the main deliverable **adds** a vector at runtime and is reversible
(the MIT-style edit is stage D). Their model was nearly broken (MATH 8% → 48%); ours already works, so the realistic
gain is the same accuracy in less time.

## 8. Conclusion

- **A "deliver vs re-check" direction exists in Ornith** and is found cheaply (200 contrast pairs, 10 minutes). It is
  stable (cosine 0.96–0.98 between halves), specific (a random vector of the same norm does far less) and it controls
  when the model stops: budget hits fall from 60–68% to 11%.
- **But Ornith's long checking is not pure waste.** Removing a large part of it (scales 0.03–0.05) loses 3–4
  benchmark tasks out of 12. At 0.015 the accuracy holds, but the gain (~18% faster) is smaller than what a 6k budget
  already gives. A random vector of the same norm costs at most one task, so the losses come from the direction.
  This is the opposite of the MIT case: there the loops were degenerate and hid an ability; here the re-checks are in
  good part the ability. In the article's words, there was no obstacle to remove, only a cost.
- **What stays recommended** is the phase-2 configuration (`configs/llama-35b-fast.sh`): the budget cuts only the
  reasoning that goes beyond 12k tokens, the steering cuts it everywhere.
- **Stage D is not done**: writing into the weights a change that already fails at runtime would only make it permanent.
- **Lessons for method.** A dev set of 21 problems with one run per configuration was too noisy to see a loss of 2
  problems; it took the benchmark. A metric of "less reasoning" alone is easy to win and says nothing about quality.

What could still be tried (not planned): applying the vector only after the reasoning passes a length threshold
(the budget already does this more simply), or a direction that separates *useless* re-checks (repeating the same
check) from useful ones. Phase 4 (self-generated data) tackles the same problem from the data side, and the shortest
*correct* solutions it selects teach exactly the distinction the vector could not make.

**Update (2 Dec 2026):** the second idea was tried in the weights as phase 3b, with a negative result: see
[PHASE3B.md](PHASE3B.md).
