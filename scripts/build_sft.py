#!/usr/bin/env python3
"""Phase 4: pick the training examples from collection runs (docs/PHASE4S.md, step 3).
  python3 scripts/build_sft.py RUN_DIR... --out sft.jsonl [--per-task 3]   # examples
  python3 scripts/build_sft.py RUN_DIR... --unsolved                       # tasks without a usable example, comma-separated
One line per example: task, messages (the conversation so far), reasoning, reply. Rules:
  - only attempts that pass the tests and the §7.1 rule (`sft_ok` of phase4_export.py); if the budget stepped in, the
    reasoning is cut at the completion point, so the budget message is never trained on;
  - the first message is always the plain task: the reference shown by `run.py --hint` is removed, and a hinted trace
    that talks about it is dropped;
  - a repair keeps its history (failed reply, test output), so the model learns to fix from real errors;
  - per task, the shortest ones; --keep FILE puts the examples of an earlier file first, untouched;
  - --concise (LoRA 3, docs/PHASE4F.md §5): no attempt the budget cut, no repeated paragraph, fewest doubts first.
"""
import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))
from phase4_export import attempts  # noqa: E402
from run import first_prompt, load_tasks  # noqa: E402

LEAK = re.compile(r"worked example|(reference|provided|given|example) (solution|implementation|code)|"
                  r"(solution|files?) (is|are|was|were) (already )?(given|provided|shown)|as if i (had|only)", re.I)
DOUBT = re.compile(r"\b(Wait|Actually|Hmm|Hold on|Let me re(?:consider|think|check|read|-read)|On second thought)\b")


def repeats(text):
    """How many paragraphs (over 80 chars) are an exact copy of an earlier one: the model going round in circles."""
    paras = [p.strip() for p in text.split("\n\n") if len(p.strip()) > 80]
    return len(paras) - len(set(paras))


def cost(e):
    """--concise order: length, plus 400 chars for every doubt marker."""
    return len(e["reasoning"]) + len(e["reply"]) + 400 * len(DOUBT.findall(e["reasoning"]))


def example(row, task):
    """The training example of one usable attempt, or None if a hinted trace gives the hint away."""
    d = ROOT / row["run"] / row["sample"]
    hinted = "# Worked example" in (d / "attempt1.prompt.md").read_text()
    reasoning = row["reasoning"]
    if row["budget_hit"]:
        reasoning = reasoning[:row["completion_point"]]
    if hinted and LEAK.search(reasoning + row["reply"]):
        return None
    messages = [{"role": "user", "content": first_prompt(task)}]
    if (d / "history.json").exists():  # scripts/hint_repair.py: the sample starts from an older failed conversation
        start = (d / "attempt1.prompt.md").read_text()
        if "A reviewer read your last answer" in start:
            return None
        history = json.loads((d / "history.json").read_text())
        assert history[0] == messages[0], f"{d}: the conversation does not start from the plain task"
        messages = history + [{"role": "user", "content": start}]
    for i in range(1, row["attempt"]):
        messages += [{"role": "assistant", "content": (d / f"attempt{i}.reply.md").read_text()},
                     {"role": "user", "content": (d / f"attempt{i + 1}.prompt.md").read_text()}]
    return {"task": row["task"], "run": row["run"], "sample": row["sample"], "attempt": row["attempt"], "hinted": hinted,
            "messages": messages, "reasoning": reasoning.strip(), "reply": row["reply"].strip()}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("runs", nargs="+")
    ap.add_argument("--tasks-dir", default=str(ROOT / "bench/phase4"))
    ap.add_argument("--out")
    ap.add_argument("--per-task", type=int, default=3)
    ap.add_argument("--unsolved", action="store_true")
    ap.add_argument("--keep")
    ap.add_argument("--concise", action="store_true")
    a = ap.parse_args()
    tasks = {t["id"]: t for t in load_tasks(set(), a.tasks_dir)}
    assert tasks and not any((ROOT / "bench" / d / t).exists() for d in ("tasks", "overthink", "exam2", "exam3", "heldout") for t in tasks), \
        "exam tasks must never be trained on"
    by_task = {}
    for run in a.runs:
        for row in attempts(Path(run).resolve(), tasks):
            got = by_task.setdefault(row["task"], [])
            ex = example(row, tasks[row["task"]]) if row["sft_ok"] and not (a.concise and row["budget_hit"]) else None
            if ex and not (a.concise and repeats(ex["reasoning"])):
                got.append(ex)
    if a.unsolved:
        print(",".join(sorted(t for t, v in by_task.items() if not v)))
        return
    picked = [e for v in by_task.values() for e in sorted(v, key=cost if a.concise else lambda e: len(e["reasoning"]) + len(e["reply"]))[:a.per_task]]
    if a.keep:
        picked = [json.loads(line) for line in Path(a.keep).read_text().splitlines()] + picked
        assert all(e["task"] in tasks for e in picked)
    assert not any("Time is up" in e["reasoning"] for e in picked)
    Path(a.out).write_text("".join(json.dumps(e) + "\n" for e in picked))
    print(f"{len(picked)} examples from {len({e['task'] for e in picked})} tasks -> {a.out}")
    for t, v in sorted(by_task.items()):
        p = [e for e in picked if e["task"] == t]
        print(f"  {t:32} usable {len(v):2}  picked {len(p)}  repairs {sum(e['attempt'] > 1 for e in p)}  "
              f"hinted {sum(e['hinted'] for e in p)}  chars {[len(e['reasoning']) + len(e['reply']) for e in p]}")


if __name__ == "__main__":
    main()
