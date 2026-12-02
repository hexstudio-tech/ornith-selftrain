# Phase 3b — Removing only the useless re-checks, in the weights: every try, why, and what it showed

🇬🇧 English · 🇮🇹 [Italiano](PHASE3B.it.md)

Status: **closed, negative result** (2 Dec 2026). A weight edit on 50 model components removes a third of the
hesitation words ("Wait", "Actually", "Hmm"), but the model re-checks just as many times, in other words ("Let
me…"). Budget hits do not fall and runs are slightly slower. No edit enters the recommended config, which stays the
phase-2 one. Context: [PHASE3.md](PHASE3.md) §8.

## In short

Phase 3 showed that pushing the model to "deliver" **everywhere** costs accuracy: many re-checks are useful. Phase 3b
tries a narrower version, in the style of the MIT article (*Sparks of Weight-Space Programming*): remove **in the
weights** only the urge to re-check **after** the solution is already complete, i.e. the re-checks that are useless
by construction.

Steps:

1. Label the useless re-checks in past reasoning with an objective rule (§1).
2. Find the "useless re-check" direction in the activations and which model components write it (§2).
3. Remove that direction from the output of the top 50 components, as a rank-1 LoRA (§3).
4. Quick probe (stage A, §4), then the full benchmark (stage C, §5).

Stage B (dev set) was skipped: phase 3 showed that 21 problems with one run per config cannot see a 2-problem loss.

## 1. Labelling the useless re-checks (`scripts/mine_postsolution.py`)

For every **passing** first attempt from phases 1–2 the final solution is known. The **completion point** is where
the reasoning already contains all of it:

- **code:** the last first-appearance, in the reasoning, of the final files' lines (lines of at least 15 chars; the
  attempt is used only if at least 60% of those lines appear in the reasoning);
- **math:** the first time the reasoning states the final answer.

After that point the solution never changed, so every re-check there was useless *for that attempt*. Only
spontaneous reasoning counts (text before "Time is up"). In passing attempts, reasoning after the completion point
is **24%** of the total.

785 decision points (paragraph breaks before a re-check or a delivery) were collected:

| Label | Meaning | Points |
|---|---|---|
| `post_recheck` | re-check after completion: useless by construction | 220 |
| `pre_recheck` | re-check before completion: contains all the useful ones | 220 |
| `post_deliver` | delivery after completion | 174 |
| `pre_deliver` | delivery before completion | 171 |

## 2. Where the urge to re-check lives (`scripts/act_dump.cpp`, `scripts/analyze_3b.py`)

`act_dump` (a small program on top of llama.cpp, no recompiling) saves, at the last token of each point, what every
layer writes into the residual stream: attention, the shared expert and each selected expert. The analysis fits one
direction per layer on training tasks and scores it on held-out tasks (AUC: 0.5 = chance).

| Question | Best AUC |
|---|---|
| Re-check or deliver? | 0.87 (layer 36) |
| Does the model "know" the solution is complete? | 0.78 (layer 20) |
| After completion: re-check or deliver? | 0.86 (layer 37) |
| Among re-checks: useless or not? | 0.78 (layer 21) |

**The number that matters:** the "useless re-check" direction and the "any re-check" direction have cosine
**0.84–0.93** in every layer. The model represents useful and useless doubt almost the same way. That the solution
is complete is readable (0.78), but weakly.

**Who writes the direction.** At layer 39 the push towards re-checking comes from about 2,100 components, but the
top 50 hold 79% of it (including attention in layers 35–39 and the layer-39 shared expert). Two sets of 50 were built:

- **top-post:** the strongest pushers after completion. They hold 93% of the post push, but also 87% of the pre push:
  **not selective**.
- **top-selective:** the strongest pushers after relative to before. 64% of the post push and 31% of the pre push:
  more selective but weaker.

## 3. The weight edit (`scripts/make_edit_lora.py`)

For each chosen component the direction u is removed from its output: `W' = W − u(uᵀW)` (the MIT article's
directional ablation, here per component). It is rank 1, so it is written as a **LoRA** and applied with
`--lora-scaled ADAPTER.gguf:ALPHA` (1 = full removal, 0.5 = half) without rewriting the 22 GB model. Controls: the
same components with a **random direction** (`randdir`) and **random components** with the true direction (`random`).
Files in `results/phase3b/adapters/` (not in the repo, 186 MB: rebuilt from the `spec-*.json` files).

## 4. Stage A — the probe (1 Dec, 18:02–19:43)

On 240 held-out points: the probability that the next token opens a hesitation ("Wait", "Actually", "Hmm", "Hold",
"But"), before and after completion, plus perplexity. Script: [`stageA.sh`](../results/phase3b/stageA.sh).

| Config | P(hesitation) after | P(hesitation) before | after / before | Perplexity |
|---|---|---|---|---|
| Base | 0.314 | 0.341 | 0.92 | 1.951 |
| **top-post L39, α 1** | **0.123** | 0.146 | 0.84 | 1.973 |
| top-selective L39, α 1 | 0.249 | 0.263 | 0.95 | 1.978 |
| top-selective L39, α 2 | 0.197 | 0.175 | 1.13 | 2.064 |
| top-selective L27, α 1 | 0.365 | 0.396 | 0.92 | 1.955 |
| Random components, L39 | 0.310 | 0.346 | 0.90 | 1.954 |
| Random direction, L39 | 0.320 | 0.348 | 0.92 | 1.953 |

- **top-post L39** is by far the strongest (hesitation after completion −61%) and both random controls do nothing:
  the effect is specific.
- **But no edit is selective.** Hesitation falls almost as much *before* completion, where the useful re-checks are.
  The "selective" version is no more selective than the base (0.95 vs 0.92). This follows from the 0.84–0.93 cosine
  of §2.
- Perplexity rises a little (+1%), except at α 2 (+6%).

top-post L39 went to the benchmark, the only edit with an effect large enough to measure, at strength 0.5 and 1.

## 5. Stage C — the benchmark (1 Dec 19:44 → 2 Dec 08:58)

Phase-2 config (KV f16, temp 0.6, 12k budget) plus the LoRA. Two runs per strength, one for the random-components
control. Script: [`stageC.sh`](../results/phase3b/stageC.sh). Raw runs: `results/Ornith-fast__p3b-*/`.

| Config | Runs | pass@1 | pass@2 | Budget hits | Avg reasoning (chars) | Min/task |
|---|---|---|---|---|---|---|
| *Phase 2, no edit* | 2 | 9 · 9 | 12 · 12 | 68% · 60% | 34,175 · 32,834 | 8.5 · 7.9 |
| top-post L39, α 0.5 | 2 | 6 · 8 | 12 · 12 | 57% · 58% | 30,188 · 28,801 | 9.5 · 9.1 |
| top-post L39, α 1 | 2 | 8 · 10 | 11 · 12 | 58% · 67% | 30,313 · 32,566 | 8.8 · 8.7 |
| Random components, α 1 | 1 | 8 | 10 | 54% | 28,673 | 10.5 |

1. **Budget hits do not fall.** 57–67% against 60–68% in phase 2: within the noise between two identical runs. The
   phase-3 criterion is not met.
2. **Accuracy roughly holds.** pass@2 11–12; pass@1 averages 7 at α 0.5 and 9 at α 1. Single tasks move around (e.g.
   `python-forth`, never solved in phase 2, is solved once at α 1) with no trend: it is noise. Reasoning and
   front-end stay 3/3 and 5/5 in every run; Rust stays 0/2.
3. **Runs are slower**, from 8.2 to 8.7–9.5 minutes per task, even though reasoning is 5–12% shorter. The random
   control is slow too (10.5), so the cost most likely comes from applying a LoRA to a MoE model in llama.cpp, not
   from the edit itself. Merging the LoRA into the weights would remove it, but there is no point for an edit that
   brings no gain.

**Why the probe looked promising and the benchmark did not.** Counting the words that open paragraphs in the
spontaneous reasoning (before "Time is up"):

| Config | Paragraphs | Opened by a hesitation | Hesitations per 10,000 chars | Opened by "Let…" |
|---|---|---|---|---|
| Phase 2 | 9,689 | 27.3% | 15.8 | 15.9% |
| α 0.5 | 9,205 | 22.4% | 12.9 | 17.6% |
| α 1 | 9,179 | 17.7% | 10.4 | 18.9% |
| Random components | 4,536 (1 run) | 25.5% | 15.5 | 17.3% |

The edit does exactly what the probe measured: at α 1 paragraphs opened by "Wait / Actually / Hmm / Hold / But" drop
by a third. But the number of paragraphs stays the same and more of them start with "Let me check…". **The edit
removed the words of doubt, not the doubt.** The model re-checks just as much and says it differently. The probe
only looked at the next token, so it could not see this.

## 6. Conclusion

- Phase 3b confirms phase 3 from another road. In Ornith's activations useless and useful doubt are almost the same
  thing (cosine 0.84–0.93), and a weight edit cannot separate them: it either hits both, or only changes the words.
- It is the opposite of the MIT case: there a small model had a concentrated flaw (loops) to remove; here "when to
  stop" is a distributed decision that depends on what the reasoning contains.
- **No edit is adopted.** The recommended config stays the phase-2 one.
- **Method lessons.** A next-token probe measures words, not behaviour: it must be confirmed on full generations.
  The random-components control also paid off for timing, showing the slowdown comes from the LoRA, not the direction.

"When to stop" is learned from examples: that is the road of [phase 4](PHASE4.md). The completion point computed here
(§1) becomes there the rule for trimming training traces (§4.1 and §7.1).
