#!/usr/bin/env python3
"""Phase 3, stage A: cheap prompt-only probe of a server configuration (no generation).

  python3 scripts/phase3_probe.py --base-url http://127.0.0.1:9102 --label cv-mid-s4   # one config
  python3 scripts/phase3_probe.py --summary                                           # table of all configs

For each held-out decision point (results/phase3/pairs/probe.jsonl) it reads the probability of the next token:
hesitation openings (Wait, Actually, Hmm, Hold, But) versus delivery openings (Now, Okay, OK, So, Final, This).
A good steering config lowers P(hesitation) and raises P(delivery) without hurting perplexity
(written next to it by run_config.sh as <label>.ppl.log).
"""
import argparse
import json
import math
import re
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "results/phase3/probe"
HES = {"Wait", "Actually", "Hmm", "Hold", "But"}
DEL = {"Now", "Okay", "OK", "So", "Final", "This"}


def next_token_probs(base, prompt):
    body = {"prompt": prompt, "n_predict": 1, "n_probs": 100, "temperature": 0, "cache_prompt": False,
            "post_sampling_probs": False}
    req = urllib.request.Request(f"{base}/completion", json.dumps(body).encode(), {"Content-Type": "application/json"})
    with urllib.request.urlopen(req, timeout=600) as r:
        top = json.load(r)["completion_probabilities"][0]["top_logprobs"]
    probs = {}
    for t in top:
        w = t["token"].strip()
        probs[w] = probs.get(w, 0) + math.exp(t["logprob"])
    return probs


def probe(base, label, points_file):
    points = [json.loads(x) for x in Path(points_file).read_text().splitlines()]
    rows = []
    for p in points:
        probs = next_token_probs(base, p["prompt"])
        rows.append({"task": p["task"], "next": p.get("label", p["next"]), "hes": sum(probs.get(w, 0) for w in HES),
                     "del": sum(probs.get(w, 0) for w in DEL)})
    mean = lambda k, sel: sum(r[k] for r in sel) / max(len(sel), 1)
    res = {"label": label, "n": len(rows), "p_hes": mean("hes", rows), "p_del": mean("del", rows),
           "p_hes_at_recheck": mean("hes", [r for r in rows if r["next"] == "recheck"]),
           "p_del_at_deliver": mean("del", [r for r in rows if r["next"] == "deliver"]),
           "p_hes_by_label": {k: mean("hes", [r for r in rows if r["next"] == k]) for k in sorted({r["next"] for r in rows})},
           "rows": rows}
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / f"{label}.json").write_text(json.dumps(res, indent=1))
    print({k: (round(v, 4) if isinstance(v, float) else v) for k, v in res.items() if k != "rows"})


def summary_3b():
    """Phase 3b: P(hesitation) after the solution was complete (should fall) vs before (should stay)."""
    print("| Config | P(hes) post-solution | P(hes) pre-solution | post / pre | Perplexity |")
    print("|---|---|---|---|---|")
    for f in sorted(OUT.glob("3b-*.json")):
        r = json.loads(f.read_text())
        h = r["p_hes_by_label"]
        post, pre = (h["post_recheck"] + h["post_deliver"]) / 2, (h["pre_recheck"] + h["pre_deliver"]) / 2
        log = f.with_suffix(".ppl.log")
        m = re.search(r"Final estimate: PPL = ([\d.]+)", log.read_text()) if log.exists() else None
        print(f"| {r['label']} | {post:.3f} | {pre:.3f} | {post / pre:.2f} | {m.group(1) if m else '?'} |")


def summary():
    print("| Config | P(hesitation) | P(delivery) | P(hes) at real re-checks | P(del) at real deliveries | Perplexity |")
    print("|---|---|---|---|---|---|")
    for f in sorted(OUT.glob("*.json")):
        r = json.loads(f.read_text())
        log = f.with_suffix(".ppl.log")
        m = re.search(r"Final estimate: PPL = ([\d.]+)", log.read_text()) if log.exists() else None
        print(f"| {r['label']} | {r['p_hes']:.3f} | {r['p_del']:.3f} | {r['p_hes_at_recheck']:.3f} | "
              f"{r['p_del_at_deliver']:.3f} | {m.group(1) if m else '?'} |")


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--base-url", default="http://127.0.0.1:9102")
    ap.add_argument("--label", default="")
    ap.add_argument("--points", default=str(ROOT / "results/phase3/pairs/probe.jsonl"))
    ap.add_argument("--summary", action="store_true")
    ap.add_argument("--summary-3b", action="store_true")
    a = ap.parse_args()
    summary_3b() if a.summary_3b else summary() if a.summary else probe(a.base_url, a.label, a.points)
