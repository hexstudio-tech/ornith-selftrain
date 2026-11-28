# Weight-space programming on Ornith, with Claude Opus 5.5 as the "weight programmer"

🇬🇧 English · 🇮🇹 [Italiano](weight-space-programming.it.md)

Analysis written by **Claude Opus 5.5** (Anthropic) for this project, November 2026.
Question: can the method in *Sparks of Weight-Space Programming* remove overthinking from Ornith 1.5 35B-A3B if
the "programmer" is Opus 5.5 instead of GPT-6 Astra?

**Short answer:** it is worth trying, as **phase 3**, after phase 2. There are good reasons it could work: same
architecture family, a behavioural defect rather than a missing capability, tools already present in llama.cpp.
There are also concrete reasons it could fail or work less well: an MoE 44 times larger, a defect that is different
from and subtler than the Qwen loop, and evaluations that cost hours instead of seconds. The proposed plan starts
with the reversible step (a runtime control vector) and touches the weights only if there is a clear signal.

---

## 1. What the article says

- **Source:** Rikiya Takehi, Jayden Teoh, Alex Zhang, Omar Khattab (MIT CSAIL), *Sparks of Weight-Space Programming:
  LLMs can natively read & write neural network weights*, blog post of 2 November 2026, with an addendum of 12 November.
  <https://rikiyat.github.io/blog/weight-space-programming/>
- **Status:** not a peer-reviewed paper; the authors call it "very early results". They do publish all logs
  (<https://github.com/RikiyaT/lm_understand-logs>) and the edited model
  (<https://huggingface.co/RikiyaT/Qwen3.5-0.8B-weight-space-programming>). The addendum lists external replications
  that **we have not verified**.
- **Idea:** "treating the weights as a program to be read and written". An LLM reads a network's weights to
  understand what it computes and edits them directly to change its behaviour. The authors stress it is not a
  specific method but a capability of the model: the LLM acts as a translator between natural language and weights.

### The result that matters to us: the Qwen3.5-0.8B loops

Qwen3.5-0.8B with thinking on often loops: 93% of its answers reached the 32,768-token limit.
Astra got a Python kernel with the weights loaded, **no GPU, no gradients and no training**, practice problems
(GSM8K and MATH, training sets) and a budget of *forward passes*. One forward pass means letting the model answer
up to 512 problems or read up to 1,024 texts.

What it found and did: it traced the loop to **one direction written by the MLPs of layers 15 and 19** and
subtracted it from 64 output columns in each of the two layers: 131,072 weights, 0.016% of the model.

| Qwen3.5-0.8B | MATH-500 | GSM8K | IFEval | Answers at the limit |
|---|---|---|---|---|
| Original | 7.9% | 13.8% | 21.0% | 93.0% |
| Edited, 10 forward passes | 12.3% | 25.7% | 49.0% | 87.2% |
| Edited, 25 forward passes | 14.1% | 25.1% | 39.9% | 86.4% |
| Edited, 50 forward passes | **48.1%** | **67.1%** | **62.3%** | **33.1%** |

The negative control matters as much as the result. On Gemma 3 270M, which does not have the loop defect, edits
improved nothing (MATH-500 from 6.8% to 7.0–7.7%). The authors' key sentence: editing weights can **remove an
obstacle that hid an ability, but cannot add an ability the model lacked**.

---

## 2. Why it is relevant to Ornith

1. **Same family.** Ornith's GGUF declares the `qwen35moe` architecture: the Mixture-of-Experts version of the
   same Qwen3.5 family, with the same hybrid attention (linear DeltaNet plus one full-attention layer every 4).
   A mechanism found in Qwen3.5 is more likely to exist here than in a model from another family.
2. **The same kind of defect.** Phase 1 showed that Ornith's main problem is "not knowing when to stop": 11 of 28
   attempts ended at the 24,000-token cap with no code. That is exactly the kind of obstacle that, according to
   the article, a weight edit can remove.
3. **Independent evidence.** The idea that a behaviour is governed by a few directions in activation space did not
   start with this article. Arditi et al. (2024) showed that refusal in chat models is mediated by a single
   direction. 2025 work such as ThinkEdit and SEAL controlled reasoning length with directions or with edits to a
   few attention heads.

---

## 3. The differences that matter

| | Qwen3.5-0.8B (article) | Ornith 1.5 35B-A3B (us) |
|---|---|---|
| Parameters | 0.8 billion, dense | 35 billion, MoE: 256 experts + 1 shared per layer, 8 active per token |
| The defect | Degenerate loops: 93% of answers at the limit | Excessive checking: 11/28 attempts at the limit; not pure loops, ~25% repeated lines |
| Where the MLP is | One matrix per layer | 257 matrices per layer, picked by a router |
| Precision | Full weights in a Python kernel | Q4_K_M on llama.cpp; the original BF16 weights are ~70 GB |
| Cost of a "forward pass" | Seconds or minutes | Hours: 28 tokens/s generating, ~250 tokens/s reading |
| Hardware | Not stated for Astra | RTX 4060 8 GB, 32 GB RAM |

Three consequences:

- **Ornith's defect is subtler.** In Qwen the loop is useless by definition: removing it can only help. In Ornith
  the urge to re-check is partly **useful**: it is probably the same ability that takes it from 5 to 11 tasks with
  test feedback. Removing the wrong direction could give shorter but more wrong answers.
- **In an MoE the direction is written by many experts.** A projection that removes a direction from the residual
  stream still works, because every output (experts, shared expert, attention) writes into the same 2,048-dimensional
  space. But applied to all 257 experts of a layer it touches ~270 million weights per layer, not 131 thousand.
  It is still a rank-1 edit per matrix, so small in structure, but not in number of weights.
- **Evaluations cost hours.** With 50 forward passes of 512 problems, the article's budget would take us weeks.
  We have to use small sets (20–40 problems) and cheap measurements wherever possible.

---

## 4. Opus 5.5 instead of Astra: what it really means

"Reading the weights natively" on a 35-billion-parameter model does not mean reading 35 billion numbers: no LLM can
do that, and even in the article, for Qwen, Astra worked through a Python kernel. The realistic role of Opus 5.5 is
that of a **researcher working with tools**:

- design the contrast sets (truncated reasoning versus short, successful reasoning, already collected in phase 1);
- write and run the analysis code: activation extraction, per-layer norms, projections, statistics;
- read the results, form a hypothesis about where the direction lives, and decide the edit;
- launch the evaluations and decide whether to keep, change or drop the edit.

Tools already on the machine:

| Tool | Used for |
|---|---|
| `llama-cvector-generator` | Computes a per-layer direction from pairs of texts (mean difference or PCA). Uses prompt reading only: costs minutes, not hours. |
| `--control-vector-scaled <file> <scale>` + `--control-vector-layer-range` | Applies the direction at runtime, without touching the weights. Supported for `qwen35moe` (`build_cvec`). |
| `llama-eval-callback` | Inspects intermediate tensors during inference. |
| `convert_hf_to_gguf.py`, `llama-imatrix`, `llama-quantize` | After a BF16 weight edit: re-conversion and re-quantization to Q4_K_M. |
| `bench/run.py` | Final evaluation, always on the same benchmark. |

**What we don't know:** the article measures Astra's abilities, not those of Opus 5.5. There is no public data on
how good Opus 5.5 is at this specific task, so the outcome is open. The advantage of this project is that no trust
is needed: every edit is measured.

---

## 5. Why it could work

1. **The defect is behavioural, not a missing capability.** When Ornith delivers, it is often nearly right (for
   example 7 of 9 tests in alphametics). The obstacle is "not delivering", which is the case where the article succeeded.
2. **Same family as the successful case**, with the same hybrid attention and the same reasoning style.
3. **The first experiment is almost free.** The control vector is computed by reading texts (about 250 tokens/s),
   applied with one flag and removed with one flag. If there is no signal, little is lost.
4. **We already have the contrast data.** The phase-1 reasoning traces contain both traces truncated by excessive
   checking and short, successful ones (AIME: 2,000–8,000 tokens).
5. **"Reasoning length" directions are documented** on other models (section 2, point 3).

## 6. Why it could fail

1. **The direction may not exist in a simple form.** Ornith's behaviour looks like a strategy ("simulate the code,
   re-check") learned with reinforcement learning, spread over many experts picked by the router. It may not
   reduce to one or two directions.
2. **Cutting the checking can lower quality.** Fewer tokens does not mean more solved tasks. The success criterion
   must be pass@2, not length.
3. **The interaction with the router is unpredictable.** An edit that changes the residual stream also changes which
   experts get picked in later layers. This effect does not exist in the article's dense model.
4. **Quantization can weaken the edit.** We edit the BF16 weights and then go back to Q4_K_M. A rank-1 projection is
   systematic and should survive, but this must be checked by comparing the quantized model with the control vector.
5. **Few forward passes.** The article's big jump only came with 50 forward passes; with 10 and 25 the gains were
   modest. We can afford far fewer full evaluations.
6. **The benchmark is small.** With 17 tasks a real gain of 1–2 tasks blends into the noise. A dedicated
   overthinking set is also needed (section 8).
7. **It adds no capability.** If the Rust tasks also fail for lack of skill, no edit of this kind will solve them.
   That part stays with phases 4 and 5.
8. **The starting result is not peer-reviewed.** The article is serious and transparent (public logs, negative
   control), but it is a blog post from early November 2026.

---

## 7. Estimated cost on this machine

| Operation | Estimate |
|---|---|
| Computing a direction with `llama-cvector-generator` (~100 text pairs) | minutes |
| Quick overthinking evaluation (30 problems, 8,000-token cap) | 1–2 hours |
| Full 17-task benchmark | 2.5–4 hours |
| Downloading the original BF16 weights | ~70 GB of disk (~346 GB free) |
| Weight projection + re-conversion + re-quantization with imatrix | a few hours, CPU only, tensor by tensor (fits in 32 GB RAM) |

---

## 8. Proposed protocol

1. **Start from phase 2.** The comparison is against the best inference configuration, not against the baseline:
   if the reasoning budget already solves the problem, phase 3 has to beat it.
2. **A dedicated overthinking set**, separate from the benchmark: about 30 short problems (MATH/GSM8K training items
   and small coding exercises not in the benchmark). Metrics: answers at the cap, average reasoning length, accuracy.
3. **Contrast pairs** from the phase-1 logs: reasoning fragments where the model "starts over" versus fragments where
   it wraps up and delivers.
4. **Control vector** with `llama-cvector-generator`; try scales (−0.25, −0.5, −1) and layer ranges (middle, late, all).
5. **Random control:** a random vector with the same norm. If it gets the same effect, the direction is not specific
   and the result does not count. This is the equivalent of the article's Gemma control.
6. **Full benchmark** on the best combination, at least 2 runs.
7. **Only if the control vector beats phase 2:** projection in the BF16 weights (`W ← W − d·dᵀ·W`) on the output
   matrices of the chosen layers, then re-conversion to GGUF and re-quantization with the same imatrix, then a new
   benchmark. The quantized model must reproduce the control vector's effect.
8. **Everything is published in `results/`**, failed attempts included.

**Stop criteria:** no drop in pass@2 compared with phase 2; no regression on the reasoning tasks; a reduction in
truncations larger than the difference between two runs of the same model.

---

## 9. Verdict

The method **can work on Ornith**, because its main defect is exactly the kind the article managed to remove, in the
same model family, and because llama.cpp already offers a reversible, cheap way to try it.

**It is not guaranteed**, and I expect a smaller effect than on Qwen. Ornith's defect is subtler, the checking we want
to reduce is partly useful, the MoE makes the edit less localized, and our evaluation budget is much lower.

Recommended order: **phase 2 first** (reasoning budget, KV cache), then the **control vector**, and only with a
measured signal the **permanent weight edit**. If it works, the result is a model that delivers sooner without losing
its speed, which is exactly the goal of this project.
