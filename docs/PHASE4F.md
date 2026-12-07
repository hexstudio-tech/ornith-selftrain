# Phase 4: LoRA 2 against the base model on the 20 new tasks

🇬🇧 English · 🇮🇹 [Italiano](PHASE4F.it.md)

Status: **LoRA 2 is not better than the base; LoRA 3 does not reason less either** (7 Dec 2026, §7). LoRA 2 plan and data:
[PHASE4E.md](PHASE4E.md). The 20 tasks: [`bench/exam3/`](../bench/exam3/), never used for training.

## In short

- On the 20 new tasks LoRA 2 solves **6 and 7 tasks** in two runs, the base model **7** in one run. That is the same: the
  difference is inside the noise of 20 tasks.
- The Rust measurement however **was not fair**: in 9 of the 12 Rust tasks the tests compare types with `==` and print them
  with `{:?}`, but the stub given to the model lacked the needed `derive`s and the spec did not say so. My mistake in writing
  the tasks, not the model's. The stubs now have the same `derive`s as the reference solution and Rust is measured again (§4).
- On the first attempt the model **always runs out of its reasoning budget** (9000 tokens): 59 first attempts out of 60. What
  we measure on the first attempt is mostly an answer written in a hurry.
- LoRA 2 seems to help **only in repairs** (second attempt, with the test errors in front of it): that is what it was trained
  on. On the first attempt nothing changes.

## 1. The numbers

pass@1 = solved on the first attempt, pass@2 = solved by the second (after seeing the failed tests).

| Run | pass@1 | pass@2 | Rust (of 12) |
|---|---|---|---|
| Base, run a | 3 | **7** | 2 |
| LoRA 2, run a | 1 | **6** | 2 |
| LoRA 2, run b | 1 | **7** | 4 |

| Task | Base | LoRA 2 a | LoRA 2 b |
|---|---|---|---|
| `frontend-tabs` | 1st | 1st | 1st |
| `javascript-mini-template` | 1st | 2nd | – |
| `javascript-query-string` | 2nd | – | 2nd |
| `python-cron-next` | 2nd | 2nd | – |
| `python-ini-config` | – | 2nd | – |
| `python-json-patch` | – | – | 2nd |
| `bash-todo` | 2nd | – | – |
| `bash-log-report` | – | – | – |
| `rust-polynomial` | – | 2nd | 2nd |
| `rust-task-plan` | 1st | – | 2nd |
| `rust-text-wrap` | 2nd | 2nd | – |
| `rust-csv`, `rust-event-bus` | – | – | 2nd |
| the other 7 Rust | – | – | – |

Almost every task passes in one run and fails in another: one attempt more or less moves the total by 1-2 tasks. To say
"better" we would need a gap of at least 3-4 tasks out of 20, or many more runs.

## 2. The flaw in the Rust tasks

On the first attempt the model sees the spec and the stub (`src/lib.rs`), **not the tests**. The tests of 9 tasks contain
`assert_eq!(..., Err(Error::X))` and `{:?}`, which need `PartialEq` and `Debug` on the types. The stub did not declare them:

| Task | Missing in the stub |
|---|---|
| `csv`, `expr-eval`, `task-plan`, `rate-limiter` | `Debug, PartialEq` on the error enum |
| `semver` | `Debug, PartialEq` on `Version`, `Req`, `ParseError` (also `Hash` on `Version`) |
| `generic-matrix` | `Debug, Clone, PartialEq` on `Matrix` and on the error |
| `event-bus` | `Debug, Copy, PartialEq` on `Flow` and `Id` |
| `polynomial`, `bit-set` | `PartialEq` on `Poly`, `Clone` on `BitSet` |

Effect: in Rust the most frequent error message is "`X` doesn't implement `Debug`" (64 times). On the second attempt the model
sees the error and often adds `Debug`, but then finds `==` missing and so on: each attempt goes on this instead of the logic.
On 3 solutions I added only `Debug` by hand: they compile one step further and stop at `==`.

The flaw hits base and LoRA the same way, so the comparison is not biased towards either, but it **pushes both towards zero**
and hides the differences. The fix: the stubs now have exactly the `derive`s of the reference solution (interface, not
solution); the 12 tasks are still valid (`--check-tasks`).

I checked the other 8 tasks (Python, JavaScript, Bash, frontend): the failures are real logic errors on cases the spec
describes.

## 3. What LoRA 2 does (and does not)

| | Base | LoRA 2 (two runs) |
|---|---|---|
| First attempts that run out of reasoning budget | 20 of 20 | 39 of 40 |
| Rust first attempts that compile | 2 of 12 | 1 of 24 |
| Second attempts solved | 4 of 17 (24%) | 11 of 38 (29%) |
| … with short reasoning (< 25,000 chars) | 2 of 9 | 9 of 24 |
| Rust second attempts that compile | 2 of 11 | 9 of 24 |

- **First attempt: no effect.** The model reasons up to the limit as before. The LoRA 2 data has a median reasoning of 3,500
  characters, but it comes from Exercism tasks easier than these: on hard tasks the model did not learn to stop earlier.
- **Repair: a small effect in the right direction.** With the test errors in front of it LoRA 2 reasons less, compiles more
  often (9 of 24 against 2 of 11) and solves a little more. This fits the data: 18 of the 30 new examples were repairs.
- **Rust: the same errors.** Leaving the `derive`s aside, what remains is wrong types (E0308), invented trait methods (`bit_or`
  instead of `bitor`, E0407), double mutable borrows (E0499) and closures that move values (E0507). The same errors as LoRA 1.

## 4. Decision

1. **Measure properly first.** Now running [`rust-fix.sh`](../results/phase4/lora2/rust-fix.sh): the 12 fixed Rust tasks, LoRA 2
   and base alternating, 2 runs each (about 6 hours). The non-Rust tasks do not change and keep the runs above.
2. **If on the fixed tasks LoRA 2 beats the base**, LoRA 3 starts from LoRA 2 with new Rust training tasks, written around the
   errors of §3 (operator traits, borrows, closures, `derive`). The 54 Rust training tasks are all used already.
3. **If it stays even**, the recipe has to change before adding data: the problem is not the data but that the first attempt
   always uses up the budget. The ways, in order: also measure with a higher budget (to see whether the model *can* solve the
   tasks when it has time); train on solutions with short reasoning but on tasks as hard as these.

## 5. The goal of LoRA 3: reason less, with the same result

In the first attempts on these tasks (base 20, LoRA 2 40) the model writes its first code block already at **7%** of the
reasoning; the rest is mostly re-reading the spec and second thoughts. On average per attempt: **about 70 doubt markers**
("Actually" 2,304 times in all, "Hmm" 1,494, "Wait" 1,176, "Let me reconsider" 759) and **identical repeated paragraphs: 0.4
for the base, 3.0 for LoRA 2**. So LoRA 2 slightly *increased* the loops. A real example (`rust-csv`): it re-reads the same
rule about `\r` four times, with four "Wait/Hmm/Actually" in a row, without changing its mind.

How LoRA 3 deals with it, whether LoRA 2 wins or not:

1. **Data collected with a tight budget.** Training solutions are generated with a lower reasoning budget (4,000 tokens
   instead of 9,000) and only those that pass the tests are kept. So the model learns from reasoning that reaches the solution
   without looping, and the result is still checked by the tests.
2. **A filter on doubts.** For the same task the solution with fewer doubt markers and no repeated paragraphs is kept, not
   only the shortest.
3. **Tasks as hard as `exam3`.** LoRA 2 learned short reasoning only on easy tasks. The new Rust training tasks must have
   specs as precise as these.
4. **Two measures.** For every LoRA, besides solved tasks: reasoning characters, share of first attempts that use up the
   budget, doubt markers and repeated paragraphs. A better LoRA solves at least as much as the base **while reasoning less**.

If the data of point 1 turns out too small (the model does not solve enough tasks within 4,000 tokens), the next step is to
shorten long but correct reasoning by removing the re-reads, and keep it only if the final answer still passes the tests.

## 6. Status (6 Dec, morning)

**Fixed Rust, measurement stopped.** On the 12 Rust tasks with the fixed stubs: base 3 of 12 (one run), LoRA 2 4 and 3 of 12
(two runs, the second stopped at 11 tasks). Still even. The measurement was stopped to move to LoRA 3 at once.

**LoRA 3 running**, from the base model (not from LoRA 2: it did not win and it increased the repeats), without the LoRA 2
data (long reasoning):

1. collection with a 4,000-token budget ([`collect.sh`](../results/phase4/lora3/collect.sh)): the 54 Rust training tasks
   (2 samples), then **15 new Rust tasks** as hard as `exam3` (3 samples), then Python, JavaScript and Bash (1 sample);
2. data with [`build_sft.py --concise`](../scripts/build_sft.py): no answers cut by the budget, no repeated paragraphs, for
   the same task the solution with fewest doubts;
3. training with the recipe of LoRA 1 and 2, then measuring on `exam3` against the base, alternating, 2 runs each
   ([`train.sh`](../results/phase4/lora3/train.sh)); the comparison includes the columns of
   [`reasoning_stats.py`](../scripts/reasoning_stats.py) (budget, characters, doubts, repeats).

The 15 new tasks are in `bench/phase4/` (list in [`new-tasks.txt`](../results/phase4/lora3/new-tasks.txt)): fractions, ring
buffer, trie, dates, priority queue, tokenizer, ledger, iterator statistics, undo/redo editor, route map, vending machine,
text index (lifetimes), retry with closures, nested config values, sparse vector. Each has the needed `derive`s in the stub
and the spec says what the tests need.

Limits: 20 tasks and 1-2 runs per model; the first-attempt comparison is shaped by the budget cut; the second attempt depends
on how clear the test messages are.

## 7. Result of LoRA 3 (7 Dec)

Data: 122 examples from 104 tasks (Rust 53, JavaScript 39, Python 25, the 15 new hard tasks only **5**), median reasoning
1,665 characters. Measured on `exam3` with the fixed stubs, alternating with the base, 2 runs each
([`compare.md`](../results/phase4/lora3/compare.md)):

| run | solved | pass@1 | budget used up | reasoning chars | doubts | repeats |
|---|---|---|---|---|---|---|
| base a | 9 | 4 | 100% | 31,745 | 65.5 | 4.8 |
| base b | 10 | 5 | 100% | 31,756 | 64.1 | 0.9 |
| LoRA 3 a | 8 | 3 | 100% | 31,427 | 60.1 | 1.2 |
| LoRA 3 b | 11 | 2 | 100% | 31,923 | 62.8 | 2.4 |

- **Solved tasks: the same** (9.5 on average for both). First attempt slightly worse (2.5 against 4.5), within the noise of
  20 tasks.
- **The goal is not reached:** on these tasks LoRA 3 reasons exactly as long as the base. Every first attempt still uses up
  the 9,000-token budget; doubt markers drop by only about 5%.
- Why: the short, clean examples come almost all from **easy** tasks, where the base already reasons briefly. The training
  loss started at 0.16 and ended at 0.03: the model already wrote almost exactly that text, so there was little to learn. On
  hard tasks the base almost never passes within 4,000 tokens on the first attempt, so the data has nearly no example of
  *short reasoning on a hard task*, which is exactly the behaviour we want.
- The base now solves 9-10 tasks instead of 7: that is the fix of the Rust stubs (§2), not a model change.

Next step (not started): the fallback of §5. Take long but correct reasoning on hard tasks, remove the re-reads and second
thoughts, and keep it only if the final answer still passes the tests. So the data contains hard tasks solved with short
reasoning.

