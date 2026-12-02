#!/usr/bin/env python3
"""Phase 3b: label re-checks as useless or not with an objective rule, and build decision points for act_dump.

  python3 scripts/mine_postsolution.py            # stats + results/phase3b/points.jsonl + prompts.txt

For every PASSING first attempt we know the final solution. The *completion point* is where the reasoning already
contains all of it:
  - code tasks: the last first-appearance, in the reasoning, of the final files' lines (lines of >= 15 chars; the
    attempt is used only if >= 60% of those lines appear in the reasoning at all);
  - math tasks: the first time the reasoning states the final answer ("= 279", "answer is 279", "boxed{279}").
After that point the solution never changed, so every re-check there was useless *for this attempt*.
Decision points (paragraph breaks before a re-check or a delivery, as in mine_contrast.py) are labelled
  post_recheck  (useless by construction)  ·  pre_recheck (before completion: contains all the useful ones)
  post_deliver / pre_deliver.
Only spontaneous reasoning counts (text before any "Time is up"). Steered phase-3 runs are excluded.
"""
import json
import random
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "bench"))
sys.path.insert(0, str(ROOT / "scripts"))
from run import first_prompt, load_tasks  # noqa: E402
from mine_contrast import DELIVER, HELDOUT, MARKER, RECHECK, esc  # noqa: E402

OUT = ROOT / "results/phase3b"


def completion_point(text, task, attempt_dir):
    if "answer" in task and isinstance(task["answer"], int):
        a = task["answer"]
        m = re.search(rf"(answer is|answer:|=|boxed\{{)\s*\**\s*{a}\b", text)
        return m.end() if m else None
    sol = attempt_dir.parent / attempt_dir.name.replace(".reasoning.md", ".solution")
    if not sol.is_dir():
        return None
    lines = {l.strip() for f in sol.rglob("*") if f.is_file() for l in f.read_text(errors="ignore").splitlines()}
    lines = [l for l in lines if len(l) >= 15 and re.search(r"[A-Za-z]", l)]
    pos = [text.find(l) for l in lines]
    found = [p + len(l) for p, l in zip(pos, lines) if p >= 0]
    if not lines or len(found) < 0.6 * len(lines):
        return None
    return max(found)


def main():
    rnd = random.Random(0)
    tasks = {t["id"]: t for d in ("bench/tasks", "bench/overthink") for t in load_tasks(set(), ROOT / d)}
    points, fracs = [], []
    for run in sorted(ROOT.glob("results/Ornith-*/*/results.json")):
        name = run.parent.parent.name
        if "p3" in name and "p3dev-base" not in name:
            continue  # steered runs
        for t in json.loads(run.read_text())["tasks"]:
            if t["id"] not in tasks or not t["attempts"][0]["passed"]:
                continue
            tr = run.parent / t["id"] / "attempt1.reasoning.md"
            if not tr.exists():
                continue
            full = tr.read_text()
            text = full.split(MARKER)[0]
            c = completion_point(text, tasks[t["id"]], tr)
            if c is None:
                continue
            fracs.append((t["id"], len(text), c, MARKER in full))
            head = ("<|im_start|>user\n" + first_prompt(tasks[t["id"]])[:800] +
                    "<|im_end|>\n<|im_start|>assistant\n<think>\n")
            paras, pos = text.split("\n\n"), 0
            starts = []
            for p in paras:
                starts.append(pos)
                pos += len(p) + 2
            for i in range(3, len(paras)):
                kind = "recheck" if RECHECK.match(paras[i]) else "deliver" if DELIVER.match(paras[i]) else None
                if not kind:
                    continue
                ctx = text[:starts[i]][-1800:]
                ctx = ctx[ctx.find("\n\n") + 2:] if "\n\n" in ctx[:-2] else ctx
                label = ("post_" if starts[i] >= c else "pre_") + kind
                points.append({"task": t["id"], "run": f"{name}/{run.parent.name}", "label": label,
                               "split": "heldout" if t["id"] in HELDOUT else "train", "prompt": head + ctx,
                               "next": paras[i][:200]})

    post = sum(n - c for _, n, c, _ in fracs)
    tot = sum(n for _, n, _, _ in fracs)
    print(f"passing first attempts with a completion point: {len(fracs)}; reasoning after completion: "
          f"{post / tot:.0%} of all characters (median attempt "
          f"{sorted((n - c) / n for _, n, c, _ in fracs)[len(fracs) // 2]:.0%})")
    hit = [(n - c) / n for _, n, c, h in fracs if h]
    if hit:
        print(f"  in attempts the budget had to close: {sum(hit) / len(hit):.0%} of the spontaneous reasoning came after completion")
    from collections import Counter
    print(Counter((p["split"], p["label"]) for p in points))

    # balanced sample for act_dump: per split, up to N of each label, at most 12 per attempt to spread over traces
    sel = []
    for split, n in (("train", 160), ("heldout", 60)):
        for lab in ("post_recheck", "pre_recheck", "post_deliver", "pre_deliver"):
            pool = [p for p in points if p["split"] == split and p["label"] == lab]
            rnd.shuffle(pool)
            per, keep = Counter(), []
            for p in pool:
                if per[(p["run"], p["task"])] < 12:
                    keep.append(p)
                    per[(p["run"], p["task"])] += 1
                if len(keep) >= n:
                    break
            sel += keep
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / "points.jsonl").write_text("".join(json.dumps(p) + "\n" for p in sel))
    (OUT / "prompts.txt").write_text("".join(esc(p["prompt"]) + "\n" for p in sel))
    print(f"{len(sel)} points ->", OUT, Counter((p["split"], p["label"]) for p in sel))
    assert all("\n" not in esc(p["prompt"]) for p in sel)


if __name__ == "__main__":
    main()
