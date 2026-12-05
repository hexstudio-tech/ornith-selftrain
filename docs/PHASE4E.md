# Phase 4, next step: Ornith's errors and the hints to fix them

🇬🇧 English · 🇮🇹 [Italiano](PHASE4E.it.md)

Status: **errors analysed, hint test finished** (4 Dec 2026, results at the end). The errors come from the first exam run of the trained model
([PHASE4S.md](PHASE4S.md)); the second one also ends at 13 of 18 (failed:
Bash, `c-react`, `python-forth` and the two Rust tasks) and its errors are not analysed here.

## In short

- In the first run the trained model fails 5 tasks out of 18. Fixing only the wrong points, **all 5 pass**; in 4 of the 5 the
  algorithm is there and the details are wrong.
- The idea to try: instead of showing the solution, give a **hint** about where to look ("check line 186"), see whether the
  model fixes it by itself, and train on those fixes.
- The hints that end up in training come **only from the training tasks**, never from the exam (§3).
- To measure it there are **8 new tasks** written for this project: [`bench/exam2/`](../bench/exam2/) (§4).

## 1. The 5 failed tasks

Every diagnosis was verified by applying the fix to Ornith's solution (second attempt) and running the real tests again. Line
numbers refer to the files in `results/Ornith-fast__p4s-lora-9k-a/`.

| Task | What is wrong | Hint: where to look, not how to fix it | With the fix |
|---|---|---|---|
| `rust-decimal` | Zero + x takes the sign of zero (line 186). Two zeros with a different number of decimals are not equal (line 249) | "Line 186: what sign does the result have if the first number is zero? Line 249: what happens comparing `0` with `0.00`?" | ✅ passes |
| `python-forth` | The name of the defined word is no longer upper-cased (line 141): it was right in the first attempt and was **broken while fixing something else**. Error message different from the expected one (line 128) | "Line 141: words are case-insensitive. Line 128: read the expected message in the test" | ✅ passes |
| `python-pov` | Only the text of two error messages (lines 57, 59 and 74) | "Compare your messages with the ones the tests expect, one by one" | ✅ passes |
| `bash-prune-snapshots` | A missing `fi` (line 196); the `-n` condition is reversed and skips every file (lines 109, 190, 213); a missing option gives an empty `10#` (lines 69–71); names with spaces are split (line 125); directories starting with `-` (line 103) | One hint for each of the 5 points | ✅ passes, but needs all of them |
| `rust-doubly-linked-list` | It **deleted `mod pre_implemented;`**, which the starting file contained. With the line back it compiles, but real errors remain: `next` and `prev` swapped in the insertions (lines 209–214 and 244–249), and a cursor that moves the head of the list when it moves (lines 141 and 158). After an insertion the cursor goes to the new node instead of staying where it was | "Compare the top of your file with the starting one", then one hint per error | ✅ passes, but needs all 4 |

Four more tasks failed the first attempt and were fixed by the model in the second: `javascript-zipper` (loop in the wrong
direction, line 18), `frontend-signup-form` (the CSS `display: flex` cancels `hidden`), `javascript-alphametics` (splits on `=`
instead of `==` and has no final case), `python-sgf-parsing` (several values for the same property).

## 2. What they have in common

1. **It gets the last piece wrong, not the idea.** Signs, zeros, messages, a missing keyword.
2. **Errors come in layers.** In `rust-decimal` the first attempt does not compile because `#[derive(Debug)]` is missing.
   Adding only that line leaves the same 3 failing tests as the second attempt: they were already there, hidden by the compile
   error. With 2 attempts the model never reaches the second layer.
3. **Rewriting the whole file loses pieces.** Across all the runs of the project, 25 of 52 attempts at
   `rust-doubly-linked-list` delete `mod pre_implemented;`.
4. **In Rust the problem is compiling.** In the 20 training tasks, 40 of 51 failed Rust attempts do not compile. The most common
   error is a missing trait (E0277, in 23 attempts), then methods that do not exist (E0599, 11), lifetimes (E0310, 7) and
   operators on references (E0369, 7).
5. **Two tasks are partly unfair.** `python-forth` and `python-pov` want exact error messages that the instructions do not give:
   they can only be learned from the failed tests. The new tasks (§4) state every text they check.

## 3. The hint experiment

**Why not the whole solution.** In the first trial, showing the solutions gave 12 passes out of 12 but none usable: the
reasoning mentioned "the worked example" 18 to 94 times. A short hint leaves the work to the model and should leave fewer
traces. This is a hypothesis to check.

| Step | What | On which tasks |
|---|---|---|
| A. Do they work? | Start from the failed attempt and give test errors + hint. **Control:** the same without the hint, with the same number of attempts | the 9 tasks failed at least once in the first run, **as a diagnosis only**: 3 trials per arm, 2 attempts |
| B. Data | Given step A, **no hints**: the base model restarts from 30 failed conversations, with 3 more attempts ([`repairs.sh`](../results/phase4/lora2/repairs.sh)). The 18 usable repairs collected so far are all in LoRA 1 | training only |
| B2. More data | 43 Rust training tasks never used before, 3 samples, 2 attempts ([`collect.sh`](../results/phase4/lora2/collect.sh)) | training only |
| C. LoRA 2 | Same training, with the previous 42 examples plus the new ones: 162 examples from 60 tasks, 141 in Rust ([`train.sh`](../results/phase4/lora2/train.sh)) | – |
| D. Measure | For now only LoRA 2, two runs, only on the 20 tasks of `bench/exam3/` ([`measure.sh`](../scripts/measure.sh), the same script for every model). The errors left become LoRA 3 | exam, `bench/exam2/`, `bench/exam3/` and the 11 Rust tasks of `bench/heldout/` |

Step A is finished (3-4 December): [`run.sh`](../results/phase4/hints/run.sh), hints in
[`exam-a.json`](../results/phase4/hints/exam-a.json), code in `scripts/hint_repair.py`. It uses the same model that made the
errors (LoRA 1). For the 5 failed tasks it starts from the second attempt, for the other 4 from the first. The hint works if the
hint arm fixes clearly more cases than the control; whether it is worth training on is told by how many fixes never mention it.

Rules decided before seeing the numbers:

- **Exam errors do not enter the LoRA.** If they did, those 18 tasks would only tell whether it memorised them, and the
  comparison with all the previous phases would be lost. Errors **of the same kind**, made on the training tasks, are used
  instead.
- **The control without hint is mandatory.** Without it, the effect of the hint cannot be told from that of one more attempt.
- **A hint says where and what to look at**, never the correct code.

## 4. The new tasks (`bench/exam2/`)

Written from scratch, so the model cannot have seen them. Each has a reference solution that passes and a starting point that
fails. They are never trained on: `scripts/build_sft.py` refuses.

| Task | What to write | Kind of error it probes |
|---|---|---|
| `rust-interval-set` | a set of ranges with `\|`, `&`, `-` | missing traits and derives, operators on references |
| `rust-text-cursor` | a cursor that edits a text, with undo | `&mut` borrows, characters and bytes |
| `rust-rule-engine` | a rule engine with closures | lifetimes and boxed closures, types without traits |
| `rust-iter-runs` | three methods for every iterator | generic bounds, laziness |
| `rust-time-span` | durations like `1h30m`, with precise errors | standard traits, messages and errors |
| `python-text-macros` | text macros, expanded when defined | upper/lower case, order of expansion |
| `javascript-json-path` | reading and changing data without modifying it | direction of the path, edge cases |
| `bash-env-merge` | merging `.env` files without executing them | quoting, missing options, names with spaces |

**Limits.** 8 tasks are few: the reference number will be the sum of several runs, not one task more or less. And they were
written knowing Ornith's errors, so they tell whether those flaws improve, not how good it is in general.

## 5. 20 more new tasks (`bench/exam3/`)

Written from scratch on 5 December to see more clearly whether LoRA 2 improves, above all in Rust. None is used for
training (`scripts/build_sft.py` refuses). Medium difficulty: each asks to follow a precise spec, with errors and edge cases
described, not a rare algorithm. The categories where Ornith already passes everything (C, reasoning) are left out; frontend
has a single task.

| Language | Tasks | What they test |
|---|---|---|
| Rust (12) | `lru-cache`, `polynomial`, `expr-eval`, `bit-set`, `tree-map`, `task-plan`, `csv`, `semver`, `text-wrap`, `generic-matrix`, `event-bus`, `rate-limiter` | borrows and `Option<Box<_>>`, traits and operators on references, bounded generics, closures in `Box<dyn FnMut>`, iterators with lifetimes, errors with `Display`, chars and bytes |
| Python (3) | `ini-config`, `cron-next`, `json-patch` | precise rules, order of errors, not changing the input |
| JavaScript (2) | `query-string`, `mini-template` | edge cases, dangerous keys, context lookup |
| Bash (2) | `log-report`, `todo` | options, odd names, unreadable files, no change on error |
| Frontend (1) | `tabs` | keyboard, ARIA, history, accessibility |

For each one the reference solution passes the tests and the starting point fails (`bench/run.py --check-tasks`). Ornith
has not tried them yet: the real difficulty will show in the first run of the base model.

## Results of step A (4 Dec 2026)

Trials solved within the second attempt, 3 per task and arm:

| Task | Without hint | With hint |
|---|---|---|
| rust-decimal, python-forth, python-pov, frontend-signup-form, javascript-alphametics, javascript-zipper | 18/18 | 18/18 |
| bash-prune-snapshots | 0/3 | 1/3 |
| python-sgf-parsing | 1/2 (one void trial) | 1/3 |
| rust-doubly-linked-list | 0/3 | 0/3 |
| **Total** | **19/26** | **20/27** |

- **The hint does not fix clearly more cases.** On the 26 valid pairs the result is 19 to 19. On the first attempt: 17 to 17.
- The void trial (`python-sgf-parsing__plain2`) is a request that timed out after 40 minutes with no reply. The script counts it as
  failed (19/27). The two trials before it were already very slow; the cause was not verified.
- **In `rust-doubly-linked-list` it helps compiling:** 6 attempts of 6 with the hint, 2 of 6 without. The program then nearly always
  crashes on a double free; the best one passes 17 tests of 19.
- **In `bash-prune-snapshots`** the last failed attempt always stops at the same test, the directory starting with `-`, even when
  the hint points at that line.
- Only 3 of the 20 fixes with a hint never mention the reviewer: the others cannot be used for training as they are.
