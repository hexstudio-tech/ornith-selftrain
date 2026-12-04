#!/usr/bin/env python3
"""Phase 4: does a short hint help the model fix its own error? (docs/PHASE4E.md §3, step A)
Takes failed attempts of a past run, rebuilds the same conversation up to the failure, and lets the model try again in
two arms with the same number of attempts: `hint` (test output + notes on where to look) and `plain` (test output only).
Run it through scripts/run_config.sh:
  BENCH=scripts/hint_repair.py BENCH_ARGS="--hints FILE.json --source RUN_DIR --samples 3" scripts/run_config.sh LABEL ...
FILE.json: [{"task": id, "attempt": the failed attempt, "notes": [...]}], plus "sample": its folder, if the run has several per task.
With `--arms plain` it collects repairs for training (docs/PHASE4E.md §3, step B); scripts/build_sft.py reads them.
  python3 scripts/hint_repair.py --report RESULTS_DIR     # table of a finished or running test
"""
import argparse
import json
import re
import sys
from datetime import datetime
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "bench"))
from run import feedback_prompt, load_tasks, run_task  # noqa: E402

ARMS = ("plain", "hint")
LEAK = re.compile(r"\b(hints?|notes?|reviewers?)\b", re.I)


def conversation(source, task, attempt, notes, sample=None):
    """The messages up to the failed attempt and the files it left, as bench/run.py had them."""
    d = source / (sample or task["id"])
    messages, edits = [], {}
    for i in range(1, attempt + 1):
        messages += [{"role": "user", "content": (d / f"attempt{i}.prompt.md").read_text()},
                     {"role": "assistant", "content": (d / f"attempt{i}.reply.md").read_text()}]
    for f in task["solution_files"]:
        edits[f] = (d / f"attempt{attempt}.solution" / f).read_text()
    text = "A reviewer read your last answer and left these notes:\n" + "\n".join(f"- {n}" for n in notes) + "\n\n" if notes else ""
    messages.append({"role": "user", "content": feedback_prompt((d / f"attempt{attempt}.tests.txt").read_text(), text)})
    return messages, edits


def report(out_dir):
    recs = json.loads((out_dir / "results.json").read_text())["tasks"]
    print("| Task | " + " | ".join(f"{a}: 1st attempt | {a}: within the 2nd" for a in ARMS) + " |\n|---|---|---|---|---|")
    rows = [(t, [r for r in recs if r["task"] == t]) for t in dict.fromkeys(r["task"] for r in recs)] + [("**Total**", recs)]
    for name, rs in rows:
        cells = []
        for arm in ARMS:
            got = [r for r in rs if r["arm"] == arm]
            cells += [f"{sum(r['passed_at'] == 1 for r in got)}/{len(got)}", f"{sum(r['passed'] for r in got)}/{len(got)}"]
        print(f"| {name} | " + " | ".join(cells) + " |")
    won = [r for r in recs if r["arm"] == "hint" and r["passed"]]
    clean = sum(not LEAK.search("".join((out_dir / r["id"] / f"attempt{i}.{k}.md").read_text()
                                        for i in range(1, r["passed_at"] + 1) for k in ("reasoning", "reply"))) for r in won)
    print(f"\nfixed with the hint: {len(won)}, of which never mention it: {clean}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--report")
    ap.add_argument("--hints")
    ap.add_argument("--source", help="results dir of the run with the failed attempts")
    ap.add_argument("--samples", type=int, default=3)
    ap.add_argument("--arms", default=",".join(ARMS))
    ap.add_argument("--attempts", type=int, default=2)
    ap.add_argument("--resume", default="")
    ap.add_argument("--base-url")
    ap.add_argument("--model")
    ap.add_argument("--tasks-dir", default=str(ROOT / "bench/tasks"))
    ap.add_argument("--server-note", default="")
    ap.add_argument("--max-tokens", type=int, default=24000)
    ap.add_argument("--request-timeout", type=int, default=2400)
    a = ap.parse_args()
    if a.report:
        return report(Path(a.report))
    a.hint = False  # run_task: that option shows the whole reference solution
    cases, source = json.loads(Path(a.hints).read_text()), Path(a.source)
    tasks = {t["id"]: t for t in load_tasks({c["task"] for c in cases}, a.tasks_dir)}
    out_dir = Path(a.resume) if a.resume else ROOT / "results" / a.model / datetime.now().strftime("%Y%m%d-%H%M")
    out_dir.mkdir(parents=True, exist_ok=True)
    file = out_dir / "results.json"
    data = json.loads(file.read_text()) if file.exists() else {
        "model": a.model, "started": datetime.now().strftime("%Y-%m-%d %H:%M"), "server": a.server_note,
        "source": a.source, "hints": cases, "tasks": []}
    done = {r["id"] for r in data["tasks"]}
    # all cases once per arm before the second sample: a partial run is already a fair comparison
    jobs = [(c, arm, f"{c.get('sample', c['task'])}__{arm}{k}") for k in range(1, a.samples + 1) for c in cases for arm in a.arms.split(",")]
    for n, (c, arm, rec_id) in enumerate(jobs, 1):
        if rec_id in done:
            continue
        print(f"[{n}/{len(jobs)}] {rec_id}", flush=True)
        messages, edits = conversation(source, tasks[c["task"]], c["attempt"], c["notes"] if arm == "hint" else [], c.get("sample"))
        history = json.dumps(messages[:-1])  # run_task extends the list; its attempt1.prompt.md is the last message
        data["tasks"].append(run_task(a, tasks[c["task"]], out_dir, rec_id, messages, edits) | {"arm": arm})
        (out_dir / rec_id / "history.json").write_text(history)
        file.write_text(json.dumps(data, indent=2))
    report(out_dir)


if __name__ == "__main__":
    main()
