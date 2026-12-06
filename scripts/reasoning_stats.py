#!/usr/bin/env python3
"""Phase 4 (docs/PHASE4F.md §5): solved tasks *and* how much the model reasons, per run.
  python3 scripts/reasoning_stats.py RUN_DIR...   (results/Ornith-fast__LABEL/DATE/)
First attempts only for the reasoning columns: budget = share that used up the reasoning budget, chars = mean reasoning
characters, doubts = mean doubt markers, repeats = mean repeated paragraphs (build_sft.py's definitions)."""
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from build_sft import DOUBT, repeats  # noqa: E402

BUDGET = 25000  # chars: a 9000-token reasoning cut is ~30k chars, see docs/PHASE4F.md §3


def stats(run):
    tasks = json.loads((run / "results.json").read_text())["tasks"]
    r1 = [(run / x["id"] / "attempt1.reasoning.md").read_text() for x in tasks if (run / x["id"] / "attempt1.reasoning.md").exists()]
    n = max(len(r1), 1)
    return {"tasks": len(tasks), "pass@1": sum(x["passed"] and x["passed_at"] == 1 for x in tasks),
            "pass@2": sum(x["passed"] for x in tasks), "budget": f"{sum(len(r) > BUDGET for r in r1) / n:.0%}",
            "chars": sum(map(len, r1)) // n, "doubts": round(sum(len(DOUBT.findall(r)) for r in r1) / n, 1),
            "repeats": round(sum(repeats(r) for r in r1) / n, 1)}


if __name__ == "__main__":
    assert repeats("a" * 90 + "\n\n" + "a" * 90) == 1
    cols = ["tasks", "pass@1", "pass@2", "budget", "chars", "doubts", "repeats"]
    print("| run | " + " | ".join(cols) + " |\n|---|" + "---|" * len(cols))
    for d in sys.argv[1:]:
        s = stats(Path(d))
        print(f"| {Path(d).parent.name.replace('Ornith-fast__', '')} | " + " | ".join(str(s[c]) for c in cols) + " |")
