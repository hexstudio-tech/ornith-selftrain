# Phase 4: LoRA 2 against the base model on the 20 new tasks

🇬🇧 English · 🇮🇹 [Italiano](PHASE4F.it.md)

Status: **LoRA 2 is not better than the base; the Rust tasks are being measured again** (6 Dec 2026). LoRA 2 plan and data:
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

Limits: 20 tasks and 1-2 runs per model; the first-attempt comparison is shaped by the budget cut; the second attempt depends
on how clear the test messages are.
