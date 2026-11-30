#!/usr/bin/env python3
"""Phase 3 metrics for one or more result dirs (each holding results.json).

  python3 scripts/phase3_stats.py results/Ornith-fast__budget12k-kvf16/*/

Budget hit = the server had to close the reasoning (closing message found in the reasoning trace).
"""
import json
import sys
from pathlib import Path

MARKER = "Time is up"


def stats(run_dir):
    run_dir = Path(run_dir)
    d = json.loads((run_dir / "results.json").read_text())
    n = hits = cut = p1 = p2 = 0
    chars = toks = secs = 0
    cats = {}
    for t in d["tasks"]:
        p1 += t["passed_at"] == 1
        p2 += t["passed"]
        c = cats.setdefault(t["category"], [0, 0])
        c[0] += 1
        c[1] += t["passed"]
        for i, a in enumerate(t["attempts"], 1):
            if "error" in a:
                continue
            n += 1
            trace = run_dir / t["id"] / f"attempt{i}.reasoning.md"
            hits += trace.exists() and MARKER in trace.read_text()
            cut += a.get("finish_reason") == "length"
            chars += a.get("reasoning_chars", 0)
            toks += a.get("usage", {}).get("completion_tokens", 0)
            secs += a.get("seconds", 0)
    k = len(d["tasks"])
    return {"run": f"{run_dir.parent.name}/{run_dir.name}", "tasks": k, "pass1": p1, "pass2": p2, "attempts": n,
            "budget_hits": hits, "cut_24k": cut, "reasoning_chars": chars // max(n, 1),
            "completion_tokens": toks // max(n, 1), "min_per_task": secs / 60 / max(k, 1),
            "by_cat": {c: f"{v[1]}/{v[0]}" for c, v in sorted(cats.items())}}


def main(dirs):
    rows = [stats(x) for x in dirs]
    print("| Run | Pass@1 | Pass@2 | Budget hits | Cut at 24k | Avg reasoning chars | Avg completion tokens | Min/task | By category (pass@2) |")
    print("|---|---|---|---|---|---|---|---|---|")
    for r in rows:
        cats = ", ".join(f"{c} {v}" for c, v in r["by_cat"].items())
        print(f"| {r['run']} | {r['pass1']}/{r['tasks']} | {r['pass2']}/{r['tasks']} | {r['budget_hits']}/{r['attempts']} "
              f"({r['budget_hits'] / max(r['attempts'], 1):.0%}) | {r['cut_24k']} | {r['reasoning_chars']} | "
              f"{r['completion_tokens']} | {r['min_per_task']:.1f} | {cats} |")
    return rows


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-check"]:  # known phase-2 run (docs/PHASE2.md): 9/17, 12/17, 15 budget hits of 25
        r = stats(Path(__file__).resolve().parent.parent / "results/Ornith-fast__budget12k-kvf16/20261128-2109")
        assert (r["pass1"], r["pass2"], r["budget_hits"], r["attempts"]) == (9, 12, 15, 25), r
        print("self-check OK")
    else:
        main(sys.argv[1:])
