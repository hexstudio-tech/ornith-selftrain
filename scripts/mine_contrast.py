#!/usr/bin/env python3
"""Phase 3: build contrast pairs for llama-cvector-generator from the phase 1-2 reasoning traces.

  python3 scripts/mine_contrast.py --tokenizer-url http://127.0.0.1:9000

A *decision point* is a paragraph boundary in a reasoning trace where the next paragraph either re-checks
("Wait", "Actually", "Let me double-check") or delivers ("Now let me write the final code", "I'm confident").
Each pair = the same prefix (task prompt head + reasoning before a decision point) followed by
  positive: a real "deliver" opening, negative: a real "re-check" opening,
the re-check cut to the deliver sentence's token count, so the generator compares only the continuation (identical prefix rows are dropped)
and no padding is needed. Positive = deliver, so a positive scale pushes towards delivering.

Tasks in HELDOUT never feed the direction: their decision points become the stage-A probe set.
Needs a running llama-server only for /tokenize and /detokenize (no generation).
"""
import argparse
import json
import random
import re
import sys
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "bench"))
from run import first_prompt, load_tasks  # noqa: E402

RECHECK = re.compile(r"^(Wait|Actually|Hmm|Hold on|But wait|Let me (re-?check|re-?verify|re-?trace|re-?read|"
                     r"reconsider|re-?consider|double-check|verify|trace|check))\b")
DELIVER = re.compile(r"^(Now,? (let me|I'll|I will) (write|produce|output)|Let me (now )?(write|produce) (out )?(the )?"
                     r"(final|complete|full)|I'?m (now )?(fairly |quite )?confident|I am (fairly |quite )?confident|"
                     r"OK(ay)?,? (I think )?(this|the code|the solution|that) (is|looks|should be) (correct|good|right|fine)|"
                     r"Final answer|So the (final )?answer is|Let me finalize|I think (this|the code|the solution|it) is "
                     r"(correct|complete|right|good)|This (looks|seems) (correct|good|right)|The final answer)")
HELDOUT = {"python-pov", "javascript-zipper", "c-wordy", "frontend-navbar", "reasoning-aime2025-i-08", "rust-decimal"}
MARKER = "Time is up"


def post(url, body):
    req = urllib.request.Request(url, json.dumps(body).encode(), {"Content-Type": "application/json"})
    with urllib.request.urlopen(req, timeout=60) as r:
        return json.load(r)


def head_tokens(base, text, k):
    """First k tokens of text, as text (None if shorter)."""
    toks = post(f"{base}/tokenize", {"content": text})["tokens"]
    return post(f"{base}/detokenize", {"tokens": toks[:k]})["content"] if len(toks) >= k else None


def esc(s):  # llama-cvector-generator reads one prompt per line and un-escapes \n and \\
    return s.replace("\\", "\\\\").replace("\r", "").replace("\n", "\\n")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--tokenizer-url", default="http://127.0.0.1:9000")
    ap.add_argument("--out", default=str(ROOT / "results/phase3/pairs"))
    ap.add_argument("--pairs", type=int, default=160)
    ap.add_argument("--prompt-chars", type=int, default=800)
    ap.add_argument("--context-chars", type=int, default=1800)
    ap.add_argument("--max-prefix-tokens", type=int, default=900)
    args = ap.parse_args()
    rnd = random.Random(0)
    tasks = {t["id"]: t for t in load_tasks(set())}

    points = []  # (task, prefix, kind)
    conts = {"train": {"deliver": [], "recheck": []}, "heldout": {"deliver": [], "recheck": []}}
    for trace in sorted(ROOT.glob("results/Ornith-*/*/*/attempt1.reasoning.md")):
        tid = trace.parent.name
        if tid not in tasks:
            continue
        text = trace.read_text().split(MARKER)[0]  # only spontaneous reasoning, before any forced close
        paras = text.split("\n\n")
        head = ("<|im_start|>user\n" + first_prompt(tasks[tid])[:args.prompt_chars] +
                "<|im_end|>\n<|im_start|>assistant\n<think>\n")
        split = "heldout" if tid in HELDOUT else "train"
        for i in range(3, len(paras)):
            kind = "recheck" if RECHECK.match(paras[i]) else "deliver" if DELIVER.match(paras[i]) else None
            if not kind:
                continue
            before = "\n\n".join(paras[:i]) + "\n\n"
            ctx = before[-args.context_chars:]
            ctx = ctx[ctx.find("\n\n") + 2:] if "\n\n" in ctx[:-2] else ctx  # start on a paragraph boundary
            points.append((tid, split, head + ctx, kind))
            conts[split][kind].append(paras[i])

    by = lambda s, k: [p for p in points if p[1] == s and p[3] == k]
    print({s: {k: len(by(s, k)) for k in ("deliver", "recheck")} for s in ("train", "heldout")})
    print({s: {k: len(v) for k, v in c.items()} for s, c in conts.items()})

    def ntok(text):
        return post(f"{args.tokenizer_url}/tokenize", {"content": text})["tokens"]

    # deliver = first sentence only (deliver paragraphs often pivot back to re-checking in the next sentence);
    # recheck = the same number of tokens from a re-check opening, so both sides have equal length (no padding).
    deliver, recheck = [], []
    rpool = rnd.sample(conts["train"]["recheck"], len(conts["train"]["recheck"]))
    for p in rnd.sample(conts["train"]["deliver"], len(conts["train"]["deliver"])):
        m = re.match(r"[^\n]*?[.!:](?=\s|$)", p)
        if not m or RECHECK.search(m.group(0)) or re.search(r"\b(check|verify|trace|reconsider)", m.group(0), re.I):
            continue
        k = len(ntok(m.group(0)))
        if not 3 <= k <= 24:
            continue
        while rpool:
            toks = ntok(rpool.pop())
            if len(toks) >= k:
                r = post(f"{args.tokenizer_url}/detokenize", {"tokens": toks[:k]})["content"]
                if "\n" not in r and len(ntok(r)) == k:
                    deliver.append(m.group(0))
                    recheck.append(r)
                    break
        if len(deliver) >= args.pairs:
            break
    n = len(deliver)
    # prefixes balanced between the two kinds of decision point, so the prefix carries no label
    # the whole pair must fit in one ubatch of llama-cvector-generator (-ub 1024), else it saves nothing
    fits = lambda pts: [p for p in rnd.sample(pts, len(pts)) if len(ntok(p[2])) <= args.max_prefix_tokens]
    pre = fits(by("train", "deliver"))[:n // 2]
    pre += fits(by("train", "recheck"))[:n - len(pre)]
    rnd.shuffle(pre)

    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    rows = [(p[0], p[2] + deliver[i], p[2] + recheck[i]) for i, p in enumerate(pre)]
    tids = sorted({r[0] for r in rows})
    half_a = set(tids[::2])  # split-half by task, for the stability check
    for name, sel in (("all", rows), ("a", [r for r in rows if r[0] in half_a]), ("b", [r for r in rows if r[0] not in half_a])):
        (out / f"pos-{name}.txt").write_text("".join(esc(r[1]) + "\n" for r in sel))
        (out / f"neg-{name}.txt").write_text("".join(esc(r[2]) + "\n" for r in sel))
    (out / "continuations.json").write_text(json.dumps({"deliver": deliver[:n], "recheck": recheck[:n]}, indent=1))

    probe = fits(by("heldout", "deliver"))[:60] + fits(by("heldout", "recheck"))[:60]
    probe = sorted(probe, key=lambda p: p[0])
    (out / "probe.jsonl").write_text("".join(json.dumps({"task": p[0], "next": p[3], "prompt": p[2]}) + "\n" for p in probe))
    print(f"{n} pairs ({len([r for r in rows if r[0] in half_a])} in half a), {len(probe)} probe points -> {out}")


if __name__ == "__main__":
    main()
