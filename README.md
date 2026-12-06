# ornith-selftrain

🇬🇧 English · 🇮🇹 [Italiano](README.it.md)

Can a small local model **train itself to be better**, autonomously, on a consumer PC?

This project tries to make [Ornith 1.5 35B-A3B](https://huggingface.co/ornith-ai/Ornith-1.5-35B-A3B) (a Mixture-of-Experts
model with ~3B active parameters per token) match or beat **Qwen3.8 27B** (dense) on coding, front-end and reasoning,
while keeping its speed advantage on modest hardware.

"Autonomous" here means: the loop *generate → verify → retrain* runs by itself, with a human deciding what to run and
checking the results. Not independent: a human stays in charge.

## Roadmap

| Phase | What | Status |
|---|---|---|
| 1 | Baseline benchmark: 17 automatically verified tasks, mostly public | ✅ done |
| 2 | Inference config: reasoning budget, KV-cache precision, sampling ([lab notebook](docs/PHASE2.md)) | ✅ done |
| 3 | Steering and weight editing against overthinking ([weight-space programming](docs/weight-space-programming.md), with Claude Opus 5.5 as the "weight programmer"; notebooks: [3](docs/PHASE3.md), [3b](docs/PHASE3B.md)) | ✅ done (negative result) |
| 4 | Self-generated training data: best-of-N solutions filtered by tests, never by an LLM judge ([strategy](docs/PHASE4.md)). First a [small experiment on 20 tasks](docs/PHASE4S.md), mostly Rust; then [its errors and hints](docs/PHASE4E.md) and [LoRA 2 against the base](docs/PHASE4F.md) | ▶ running |
| 5 | Fine-tuning (rejection-sampling SFT, then DPO on pass/fail pairs), re-measured on the benchmark | planned |

Details, goals and pass criteria for every phase: [docs/ROADMAP.md](docs/ROADMAP.md).

Verification is **objective only**: unit tests, compilers, Playwright and axe-core. No LLM-as-judge, so the model cannot
learn to please a judge instead of solving the task.

## The benchmark (phase 1)

17 tasks, all checked automatically. Coding tasks follow the [Aider Polyglot](https://aider.chat/docs/leaderboards/)
method: the model sees the instructions and the files to edit (tests hidden), returns whole files, tests run;
if they fail it sees the test output and gets **one** more attempt. We report pass@1 and pass@2 (after the retry).

| Category | Tasks | Source | Checked with |
|---|---|---|---|
| Python | `forth`, `pov`, `sgf-parsing` | Aider Polyglot (Exercism) | pytest |
| JavaScript | `alphametics`, `zipper` | Aider Polyglot (Exercism) | jest |
| Rust | `decimal`, `doubly-linked-list` | Aider Polyglot (Exercism) | cargo test |
| C | `react`, `wordy` | Exercism C track | Unity + `-Wall -Werror` |
| Front-end | `navbar`, `pricing-grid`, `todo-app`, `signup-form`, `data-table` | original (this repo) | Playwright + axe-core (WCAG 2 A/AA) |
| Reasoning | AIME 2025 I #5, #8; ARC-AGI-1 eval `0c786b71` | public | exact answer match |

Why these: the public tasks can be compared with what other people report for the same exercises, and anyone can
re-run them. No public front-end benchmark is both objective and small, so the 5 front-end tasks are original:
plain HTML/CSS/JS with precise specs for behaviour, responsive layout, keyboard use and accessibility.

Every task ships a reference solution. `--check-tasks` proves each task is valid: the reference passes, the stub fails.

## Results

Baseline, 27–28 Nov 2026: **Ornith 1.5 35B-A3B** (Q4_K_M, llama.cpp "fast" profile, KV cache q4_0, temp 0.6,
thinking on) on an RTX 4060 8 GB + Ryzen 5 7600 + 32 GB DDR5, ~28 tokens/s.
Full table: [`results/Ornith-1.5-35B-A3B-fast/20261127-2109/summary.md`](results/Ornith-1.5-35B-A3B-fast/20261127-2109/summary.md).

| Category | Tasks | Pass@1 | Pass@2 |
|---|---|---|---|
| Reasoning | 3 | 3 | 3 |
| Front-end | 5 | 2 | 4 |
| JavaScript | 2 | 0 | 2 |
| C | 2 | 0 | 1 |
| Python | 3 | 0 | 1 |
| Rust | 2 | 0 | 0 |
| **Total** | **17** | **5 (29%)** | **11 (65%)** |

What the baseline shows:

- **Overthinking is the main failure.** 11 of 28 attempts hit the 24k-token cap while still reasoning, with no code
  written. All 6 attempts on `python-sgf-parsing` and both Rust tasks ended this way. The traces are not plain loops:
  the model "runs" its own code by hand, line by line, finds a bug, redrafts, and never commits (~25% repeated lines).
- **It fixes well from test feedback**: pass@1 → pass@2 goes from 5 to 11. Most first-attempt failures were small
  (2 of 9 jest tests in `alphametics`, 2 of 19 in `zipper`).
- **Reasoning is solid** (3/3), and short when it works (2k–8k tokens).
- **Contamination is visible**: on `c-react` the trace recalls the upstream Exercism header from memory.

Next target: make it commit to an answer sooner, first with a reasoning budget (phase 2), then with steering (phase 3).

**Phase 2, done** (full details in [docs/PHASE2.md](docs/PHASE2.md)): a 12,000-token reasoning budget brings attempts
cut with no code from 11/29 to 0, pass@1 from 5 to 9 (reproducible over 10 runs), and makes runs 1.6× faster. Pass@2 goes from 11 to 12, within the
noise (two identical runs differ by up to 3 tasks). Temperature 1.0 is clearly worse than 0.6; an 18k budget does not
help; a 6k budget gives almost the same results ~40% faster still. Recommended: KV f16, temp 0.6, budget 12k (or 6k for speed).

**Phase 3, done, negative result** ([docs/PHASE3.md](docs/PHASE3.md)): a "deliver instead of re-checking" direction
found in the model's activations and added at runtime with `--control-vector`. It is real and specific (a random
vector does far less) and cuts budget hits from 60–68% to 11%, but the reasoning it removes was useful: benchmark
pass@2 drops from 12 to 8.5 (scales 0.05 and 0.03, two runs each). At 0.015 accuracy holds but the speed-up (~18%)
is smaller than a 6k budget gives. The phase-2 configuration stays recommended.

Raw replies, reasoning traces, test outputs and final files for every attempt are in [`results/`](results/).

## Recommended setup (result of phase 2)

The configuration that came out of phase 2, ready to use: [`configs/llama-35b-fast.sh`](configs/llama-35b-fast.sh).
Compared with the usual Q4_K_M "fast" profile it changes three things:

| Flag | Before | Now | Why |
|---|---|---|---|
| KV cache | `-ctk q4_0 -ctv q4_0` | `-ctk f16 -ctv f16` | Same speed, ~0.2 GB more VRAM, steadier results |
| Reasoning budget | none | `--reasoning-budget 12000` + closing message | No more replies with no code; pass@1 from 5 to 9 |
| Temperature | 0.6 | 0.6 (kept) | 1.0, the GGUF default, is clearly worse |

For more speed in interactive use, `--reasoning-budget 6000`: about the same results, ~40% faster.
The closing message starts with two newlines on purpose, so it is not glued to the last word of the reasoning.
Measurements and reasons: [docs/PHASE2.md](docs/PHASE2.md).

Optional, from phase 3: `STEER=1 configs/llama-35b-fast.sh` adds a weak "deliver" control vector (scale 0.015, layers
10–25). The model stops on its own more often (the budget has to step in 35% of the time instead of 64%), runs are
~18% faster, pass@2 is unchanged over 2 runs. Details: [docs/PHASE3.md](docs/PHASE3.md).

## Run it

Requirements: Python 3.10+, Node 18+, Rust (`cargo`), `gcc` + `make`, and any OpenAI-compatible endpoint
(llama.cpp `llama-server`, vLLM, Ollama, ...).

```bash
cd bench && npm install && npx playwright install chromium --only-shell && cd ..
python3 bench/run.py --check-tasks                       # validate the benchmark itself
python3 bench/run.py --base-url http://127.0.0.1:8002/v1 --model Ornith-1.5-35B-A3B-fast
python3 bench/run.py --tasks python-forth,frontend-navbar  # a subset
```

The harness does not send sampling parameters: it uses the server defaults, recorded in each result's `summary.md`.
Results land in `results/<model>/<date>/`.

## Limits (read before quoting numbers)

- **Since 2 Dec 2026 `bench/tasks/` also contains `bash-prune-snapshots`** (18 tasks). Phase 1–3 numbers are on the original 17.
- **17 tasks is small**: one task = ~6 points. Use it to track progress of one setup over time, not to rank models.
- **Contamination**: the public tasks (Exercism, AIME 2025, ARC-AGI) may be in the training data of any model.
- A subset of Aider Polyglot is not the full 225-exercise leaderboard; the numbers are not directly comparable to it.
- One run per task. Sampling noise is real; repeat runs before drawing conclusions from small differences.
- Each reply is capped at 24,000 tokens (reasoning included). A reply that hits the cap without code counts as a failed attempt.

## License

Free to use, copy, modify and share for any **non-commercial** purpose (personal use, study, research, teaching,
non-profit organisations). Commercial use is not allowed.

| What | License |
|---|---|
| Code (`bench/`, `scripts/`, `configs/`) and the original front-end tasks | [PolyForm Noncommercial 1.0.0](LICENSE) |
| Documentation and text (`README*.md`, `THIRD_PARTY*.md`, `docs/`, `results/`) | [CC BY-NC 4.0](LICENSE-DOCS) |
| Third-party tasks (Exercism, ARC-AGI, AIME) | their own licenses, see [THIRD_PARTY.md](THIRD_PARTY.md) |

Two licenses because each is built for its kind of content: PolyForm for software, Creative Commons for text.
Note that non-commercial licenses are not "open source" in the OSI sense. Copies obtained before 28 Nov 2026
(commit `5e1b758`) remain under MIT.
