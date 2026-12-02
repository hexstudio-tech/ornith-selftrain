#!/usr/bin/env python3
"""Phase 4: turn collection runs into one JSON record per attempt, plus the pilot numbers (docs/PHASE4.md §3, §7).
  python3 scripts/phase4_export.py RUN_DIR [RUN_DIR...] [--tasks-dir bench/phase4] [--out results/phase4/attempts.jsonl]
RUN_DIR = a bench/run.py results dir (with --samples N, record ids are <task>__s<k>).
Per attempt: prompt, reasoning, reply, passed, budget_hit, completion point (passing attempts, spontaneous reasoning
only, rule of scripts/mine_postsolution.py) and `sft_ok` = the §7.1 rule: passed, and either the budget never stepped
in, or the completion point comes before the interruption. Nothing is dropped here: selection happens in phase 5.
"""
import argparse
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))
from mine_postsolution import completion_point  # noqa: E402
from run import load_tasks  # noqa: E402  (mine_postsolution already put bench/ on the path)

MARKER = "Time is up"


def attempts(run_dir, tasks):
    d = json.loads((run_dir / "results.json").read_text())
    for rec in d["tasks"]:
        task_id = rec.get("task", rec["id"])
        task = tasks.get(task_id)
        if task is None:
            continue
        for i, a in enumerate(rec["attempts"], 1):
            if "error" in a:
                continue
            base = run_dir / rec["id"] / f"attempt{i}"
            reasoning = Path(f"{base}.reasoning.md").read_text()
            prompt = Path(f"{base}.prompt.md")
            cut = reasoning.find(MARKER)
            spont = reasoning if cut < 0 else reasoning[:cut]
            cp = completion_point(spont, task, Path(f"{base}.reasoning.md")) if a["passed"] else None
            yield {
                "task": task_id, "sample": rec["id"], "run": str(run_dir.relative_to(ROOT)), "attempt": i,
                "category": rec["category"], "passed": a["passed"], "budget_hit": cut >= 0,
                "finish_reason": a.get("finish_reason"), "seconds": a.get("seconds", 0),
                "completion_tokens": a.get("usage", {}).get("completion_tokens", 0),
                "reasoning_chars": len(reasoning), "spontaneous_chars": len(spont), "completion_point": cp,
                "sft_ok": bool(a["passed"] and (cut < 0 or cp is not None)),
                "prompt": prompt.read_text() if prompt.exists() else None,  # older runs did not save it
                "reasoning": reasoning, "reply": Path(f"{base}.reply.md").read_text(),
            }


def summary(rows):
    by_task = {}
    for r in rows:
        by_task.setdefault(r["task"], {}).setdefault((r["run"], r["sample"]), []).append(r)  # same id in 2 runs = 2 samples
    n, k = len(by_task), sum(len(v) for v in by_task.values())
    solved = sum(any(r["passed"] for s in v.values() for r in s) for v in by_task.values())
    first = [s[0] for v in by_task.values() for s in v.values()]  # attempt 1 of every sample
    mixed = sum(0 < sum(s[0]["passed"] for s in v.values()) < len(v) for v in by_task.values())
    passed = [r for r in rows if r["passed"]]
    hours = sum(r["seconds"] for r in rows) / 3600
    ok = sum(r["sft_ok"] for r in rows)
    print(f"tasks {n} · samples {k} · attempts {len(rows)} · {hours:.1f} h ({hours * 60 / max(k, 1):.1f} min/sample)")
    print(f"yield (task with >= 1 pass, any attempt): {solved}/{n}")
    print(f"mixed tasks (attempt 1 passes in some samples, not all): {mixed}/{n}  -> right/wrong DPO pairs")
    print(f"attempt-1 pass rate: {sum(r['passed'] for r in first)}/{len(first)}")
    print(f"budget hits: {sum(r['budget_hit'] for r in rows)}/{len(rows)}")
    print(f"passing attempts {len(passed)}, usable for SFT under §7.1: {ok} ({ok / max(len(passed), 1):.0%})")
    print(f"useful yield: {ok / max(hours, 1e-9):.1f} SFT-usable attempts per hour")
    for cat in sorted({r["category"] for r in rows}):
        c = [r for r in first if r["category"] == cat]
        print(f"  {cat:11} attempt-1 pass {sum(r['passed'] for r in c)}/{len(c)}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("runs", nargs="+")
    ap.add_argument("--tasks-dir", default=str(ROOT / "bench/phase4"))
    ap.add_argument("--out", default=str(ROOT / "results/phase4/attempts.jsonl"))
    a = ap.parse_args()
    tasks = {t["id"]: t for t in load_tasks(set(), a.tasks_dir)}
    rows = [r for d in a.runs for r in attempts(Path(d).resolve(), tasks)]
    Path(a.out).parent.mkdir(parents=True, exist_ok=True)
    with open(a.out, "w") as f:
        for r in rows:
            f.write(json.dumps(r) + "\n")
    print(f"wrote {len(rows)} attempts -> {a.out}")
    summary(rows)


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-check"]:  # known phase-2 run (docs/PHASE2.md): 15 budget hits in 25 attempts
        run = ROOT / "results/Ornith-fast__budget12k-kvf16/20261128-2109"
        rows = list(attempts(run, {t["id"]: t for t in load_tasks(set(), ROOT / "bench/tasks")}))
        assert (len(rows), sum(r["budget_hit"] for r in rows)) == (25, 15), (len(rows), sum(r["budget_hit"] for r in rows))
        assert all(r["completion_point"] is None for r in rows if not r["passed"])
        print("self-check ok;", sum(r["sft_ok"] for r in rows), "of", sum(r["passed"] for r in rows), "passing attempts SFT-usable")
    else:
        main()
