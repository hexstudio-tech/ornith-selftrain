#!/usr/bin/env python3
"""Import MATH (Hendrycks et al. 2021) train problems into bench/phase4/ and bench/heldout/ as reasoning tasks.

Usage: python3 scripts/import_math.py sources/hendrycks-math/math.jsonl [per_stratum=10]
Train split only, levels 3-5, answer = last \\boxed{} and a plain integer. Balanced: per_stratum problems for each
(subject, level), picked by content hash (reproducible); 1 in 10 goes to bench/heldout/. Problems in the dev set
(bench/overthink/) are excluded by text. The MATH test split is never used.
"""
import hashlib
import json
import re
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def last_boxed(sol):
    i = sol.rfind("\\boxed{")
    if i < 0:
        return None
    depth, start = 0, i + len("\\boxed{")
    for j in range(start, len(sol)):
        depth += {"{": 1, "}": -1}.get(sol[j], 0)
        if depth < 0:
            return sol[start:j]
    return None


def int_answer(sol):
    a = last_boxed(sol)
    a = a and a.replace(" ", "").replace("{,}", "").replace("\\!", "")
    return int(a) if a and re.fullmatch(r"-?\d+", a) else None


def norm_hash(text):
    return hashlib.sha256(" ".join(text.split()).lower().encode()).hexdigest()


def main(path, per_stratum=10):
    dev = {norm_hash(p.read_text()) for p in (ROOT / "bench" / "overthink").glob("reasoning-math-*/instructions.md")}
    strata = {}
    for row, line in enumerate(Path(path).read_text().splitlines()):
        r = json.loads(line)
        if r["split"] != "train" or r["level"] not in ("Level 3", "Level 4", "Level 5"):
            continue
        ans = int_answer(r["solution"])
        h = norm_hash(r["problem"])
        if ans is None or h in dev:
            continue
        strata.setdefault((r["subject"], r["level"][-1]), []).append((h, row, r, ans))
    counts = {"phase4": 0, "heldout": 0}
    for d in ("phase4", "heldout"):
        for t in (ROOT / "bench" / d).glob("math-*"):
            shutil.rmtree(t)
    for (subject, level), items in sorted(strata.items()):
        for k, (h, row, r, ans) in enumerate(sorted(items)[:per_stratum]):
            split = "heldout" if k == 0 else "phase4"  # first of each stratum: 1 in per_stratum held out
            dst = ROOT / "bench" / split / f"math-{subject.replace('_', '-')}-l{level}-{row}"
            dst.mkdir(parents=True)
            (dst / "instructions.md").write_text(r["problem"].strip() + "\n")
            (dst / "task.json").write_text(json.dumps({
                "id": dst.name, "category": "reasoning", "language": "math", "split": split,
                "source": f"MATH (Hendrycks et al.), train split, {subject}, Level {level}, row {row}",
                "source_url": "https://huggingface.co/datasets/EleutherAI/hendrycks_math", "license": "MIT",
                "answer": ans, "reference_solution": r["solution"]}, indent=2) + "\n")
            counts[split] += 1
    print(f"strata: {len(strata)}, usable per stratum min {min(map(len, strata.values()))}; imported {counts}")


if __name__ == "__main__":
    assert int_answer("so $\\boxed{1{,}024}$.") == 1024 and int_answer("\\boxed{\\frac{1}{2}}") is None
    assert last_boxed("a \\boxed{x^{2}} b \\boxed{-7}") == "-7"
    main(sys.argv[1], *map(int, sys.argv[2:3]))
