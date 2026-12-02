# Phase 4, small experiment: can Ornith be taught some Rust?

🇬🇧 English · 🇮🇹 [Italiano](PHASE4S.it.md)

Status: **running** (2 Dec 2026). All steps are queued and start one after the other; nothing has been trained yet.

## In short

Before the large-scale collection ([PHASE4.md](PHASE4.md) §8) the whole loop is tried on a small scale:

1. the model solves **20 new tasks** (11 Rust, 3 Bash, 2 Python, 2 JavaScript, 2 C);
2. on those it fails, it is taught the solution;
3. a LoRA is trained on those 20 tasks;
4. it is measured on the **exam**: the 17 benchmark tasks plus a new Bash one, never used for training.

Everything runs locally as far as possible (RTX 4060 8 GB, 32 GB RAM).

## 1. Why Rust

In the phase-2 runs with KV f16 and 6k and 12k budgets the two Rust exam tasks always failed: 16 attempts, and in
**15 the code does not compile**. Some of the errors are craft, not logic: `rust-decimal` misses `use std::ops::Add`
(E0405); while fixing it, one run loses `Debug` on the type and the errors become 43 (E0277). `rust-doubly-linked-list`
has borrow checker, type and `unsafe` errors. The compiler reports them objectively, so they are a good target.

## 2. The tasks

**Training** ([`tasks.txt`](../results/phase4/small/tasks.txt)), all from Exercism, validated:

| Language | Tasks | Why |
|---|---|---|
| Rust (11) | circular-buffer, macros, xorcism, parallel-letter-frequency, sublist, robot-simulator, fizzy, simple-linked-list, paasio, clock, luhn-trait | traits, generics, operators, ownership |
| Bash (3) | list-ops, rail-fence-cipher, satellite | new language in the project |
| Python (2) | satellite, rest-api | trees and nested data |
| JavaScript (2) | simple-linked-list, connect | data structures |
| C (2) | linked-list, binary-search-tree | pointers and memory |

**Exam** (`bench/tasks/`, 18 tasks): the usual 17 plus `bash-prune-snapshots`, written for this project: a script that
deletes old backups according to a retention policy, with 12 tests. The historical totals of phases 1–3 stay on 17
tasks; the new one is reported separately.

No exam exercise is in the training set, in any language. Some are **close** though (`simple-linked-list` and
`doubly-linked-list`): this is intended, because we want to see whether the skill transfers, but keep it in mind when
reading the results.

## 3. Steps

| # | Step | Where | Estimate | Status |
|---|---|---|---|---|
| 1 | Base model at a **9k** budget: exam × 2 runs, 20 tasks × 4 samples ([`run.sh`](../results/phase4/small/run.sh)) | local GPU | ~13 h | ▶ running |
| 2 | Teach the tasks never solved (below) | local GPU | a few hours | queued ([`teach.sh`](../results/phase4/small/teach.sh)) |
| 3 | Build the SFT data with the [PHASE4 §7.1](PHASE4.md) rule | CPU | minutes | queued (`scripts/build_sft.py`) |
| 4 | Feasibility test of local training (§4) | local GPU | first training step | queued ([`train.sh`](../results/phase4/small/train.sh)) |
| 5 | Train the LoRA | local, if step 4 succeeds | to measure | queued |
| 6 | Exam × 2 runs with the LoRA, same config as step 1 | local GPU | ~4 h | queued |

The 9k budget sits between 6k and 12k and had never been measured: that is why step 1 also repeats the exam with the
base model. The only valid comparison is 9k against 9k.

**How a never-solved task is taught** (step 2), from the least to the most invasive:

1. more repair rounds with the compiler or test errors, instead of one;
2. if that is not enough, the reference solution is shown and the model rewrites reasoning and code. Only what passes
   the tests is kept, and training happens **without** the hint in the prompt ([PHASE4 §4.3](PHASE4.md)).

## 4. Training locally: what is realistic

Only quantized GGUFs are on this machine, and standard tools cannot train a LoRA on them. The original weights are
needed; they are public on Hugging Face.

| Road | Download | Pros | Cons |
|---|---|---|---|
| **A. 35B locally, one layer at a time** | 72 GB | it is the model we really use | the original weights are read from the SSD one layer at a time (~1.7 GB), twice per step: slow. Code written (`scripts/train_lora_stream.py`), tried on the real model only forward and on the CPU: loss 0.136 on 300 tokens of one of its own traces, 34 s. **GPU memory and the backward pass are still untested** |
| **B. 9B locally (QLoRA)** | 19 GB | standard tools | a different model: it needs its own exam baseline and says nothing certain about the 35B. With long traces 8 GB is borderline |
| **C. 35B on a rented GPU** | 72 GB (on the server) | the simplest | not local: only if A and B fail, and only after an explicit decision |

Order: A, then B, then C. Step 4 is the first step of A: if the initial loss is absurd or memory is not enough, it stops.

`train_lora_stream.py` passes every example of the batch through a layer before reading the next one, keeps in RAM what
enters each layer, then walks back recomputing it. The LoRA (rank 16) touches the shared expert of every layer and the
full-attention projections; routed experts and linear attention stay fixed. `--self-check` compares the gradients with
plain autograd on a tiny model.

## 5. How to read the result

Decided **before** seeing the numbers:

- **Main signal:** how many Rust exam attempts **compile** (phase 2: 1 of 16) and how many pass.
- **No damage:** pass@2 on the 17 tasks does not fall by more than the gap between the two base runs.
- Solving the 20 training tasks **does not count** as evidence: the model has seen them.

Limits to keep in mind:

- the exam has only **2 Rust tasks and 1 Bash task**. Going from 0 to 1 can be luck, which is why compilation is
  tracked too. If there is a signal, it must be confirmed on the 11 Rust tasks of `bench/heldout/`, also never trained on;
- 20 tasks are few: expect fewer repeated mistakes, not general Rust knowledge;
- Exercism exercises are public and the model may have seen them already.

**If it works:** move on to the full phase-4 collection. **If it does not:** check whether the LoRA at least learned
the 20 tasks. If so, more data is needed; if not, the problem is in the training.
