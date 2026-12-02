#!/usr/bin/env python3
"""Phase 3b: where does the urge to re-check a finished solution live?

  python3 scripts/analyze_3b.py      # reads results/phase3b/{points.jsonl,acts.bin}, writes results/phase3b/analysis.json

1. Decodability: per layer, a mean-difference direction fit on TRAIN tasks, scored (AUC) on HELD-OUT tasks.
2. The "useless re-check" direction u_L = mean(post_recheck) - mean(post_deliver), per layer, and its cosine with
   the plain re-check direction and with the phase-3 control vector.
3. Attribution: what each component (attention, shared expert, each routed expert) writes along u at a readout
   layer, post_recheck minus post_deliver, and how concentrated that is.
"""
import json
import sys
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))
from acts import load  # noqa: E402

D = ROOT / "results/phase3b"


def auc(pos, neg):
    s = np.concatenate([pos, neg])
    r = s.argsort().argsort() + 1
    return (r[:len(pos)].sum() - len(pos) * (len(pos) + 1) / 2) / (len(pos) * len(neg))


def unit(v):
    return v / (np.linalg.norm(v, axis=-1, keepdims=True) + 1e-12)


def main():
    pts = [json.loads(l) for l in (D / "points.jsonl").read_text().splitlines()]
    a = load(D / "acts.bin")
    assert len(pts) == a["l_out"].shape[0], (len(pts), a["l_out"].shape)
    lab = np.array([p["label"] for p in pts])
    tr = np.array([p["split"] == "train" for p in pts])
    X = a["l_out"]  # [N, L, E]
    L = X.shape[1]
    m = lambda sel: X[sel].mean(0)  # [L, E]
    res = {}

    # 1. decodability
    tests = {
        "recheck_vs_deliver": (np.char.endswith(lab, "recheck"), np.char.endswith(lab, "deliver")),
        "post_vs_pre (knows it is done?)": (np.char.startswith(lab, "post"), np.char.startswith(lab, "pre")),
        "post: recheck_vs_deliver (the target)": (lab == "post_recheck", lab == "post_deliver"),
        "recheck: post_vs_pre (useless vs other re-checks)": (lab == "post_recheck", lab == "pre_recheck"),
    }
    print("AUC on held-out tasks, per layer (0.5 = chance):")
    print("layer " + " ".join(f"{l:5d}" for l in range(0, L, 3)))
    res["auc"] = {}
    for name, (P, N) in tests.items():
        w = unit(m(P & tr) - m(N & tr))  # [L, E]
        sc = np.einsum("nle,le->nl", X, w)
        A = np.array([auc(sc[P & ~tr, l], sc[N & ~tr, l]) for l in range(L)])
        res["auc"][name] = A.round(3).tolist()
        print(f"{name}\n      " + " ".join(f"{x:5.2f}" for x in A[::3]) + f"   best L{A.argmax()} {A.max():.2f}")

    # 2. directions
    u = m(lab == "post_recheck") - m(lab == "post_deliver")  # all tasks: more data for the edit direction
    r = m(np.char.endswith(lab, "recheck")) - m(np.char.endswith(lab, "deliver"))
    cos_ur = (unit(u) * unit(r)).sum(-1)
    try:
        from gguf import GGUFReader
        cv = {int(t.name.split(".")[1]): np.array(t.data, np.float32) for t in
              GGUFReader(str(ROOT / "results/phase3/vectors/deliver-mean-all.gguf")).tensors}
        cos_cv = np.array([-(unit(u[l]) @ unit(cv[l])) if l in cv else np.nan for l in range(L)])
    except ImportError:
        cos_cv = np.full(L, np.nan)
    print("\ncos(useless-recheck dir, any-recheck dir) by layer:", np.round(cos_ur[::3], 2))
    print("cos(useless-recheck dir, -phase3 vector) by layer:   ", np.round(cos_cv[::3], 2))
    print("|u| / |l_out| by layer:", np.round((np.linalg.norm(u, axis=-1) / np.linalg.norm(X.mean(0), axis=-1))[::3], 3))
    res["cos_u_r"] = cos_ur.round(3).tolist()
    res["cos_u_cvec"] = np.nan_to_num(cos_cv).round(3).tolist()
    np.save(D / "u_dirs.npy", unit(u).astype(np.float32))  # per-layer unit directions, used by the weight edit

    # 3. attribution along u at a readout layer: every component of layers <= R, post_recheck minus post_deliver
    PR, PD = lab == "post_recheck", lab == "post_deliver"
    res["attribution"] = {}
    for R in (19, 27, 39):
        ur = unit(u[R])
        comp = {}
        for l in range(R + 1):
            comp[("attn", l)] = (a["attn"][PR, l] @ ur).mean() - (a["attn"][PD, l] @ ur).mean()
            comp[("shexp", l)] = (a["shexp"][PR, l] @ ur).mean() - (a["shexp"][PD, l] @ ur).mean()
            pr = np.einsum("nue,e->nu", a["moe"][:, l], ur)  # each selected expert's write along u
            for e in range(256):
                s_pr = (pr[PR] * (a["topk"][PR, l] == e)).sum() / PR.sum()
                s_pd = (pr[PD] * (a["topk"][PD, l] == e)).sum() / PD.sum()
                if s_pr or s_pd:
                    comp[(f"exp{e}", l)] = s_pr - s_pd
        tot = sum(comp.values())
        items = sorted(comp.items(), key=lambda kv: -kv[1])
        pos = sum(v for v in comp.values() if v > 0)
        cum = np.cumsum([v for _, v in items if v > 0]) / pos
        by_kind = {k: sum(v for (n, _), v in comp.items() if (n.startswith("exp") if k == "experts" else n == k))
                   for k in ("attn", "shexp", "experts")}
        print(f"\nreadout layer {R}: total gap along u = {tot:.3f} (attn {by_kind['attn']:.3f}, shared expert "
              f"{by_kind['shexp']:.3f}, routed experts {by_kind['experts']:.3f}); {len(comp)} components")
        print(f"  share of the positive push held by the top 10 / 50 / 200 components: "
              f"{cum[min(9, len(cum) - 1)]:.0%} / {cum[min(49, len(cum) - 1)]:.0%} / {cum[min(199, len(cum) - 1)]:.0%}")
        print("  top 15:", ", ".join(f"{n}@L{l} {v:+.3f}" for (n, l), v in items[:15]))
        res["attribution"][R] = {"total": float(tot), "by_kind": {k: float(v) for k, v in by_kind.items()},
                                 "top": [[n, l, float(v)] for (n, l), v in items[:300]],
                                 "cum_top": [float(cum[min(k, len(cum) - 1)]) for k in (9, 49, 199)]}
    (D / "analysis.json").write_text(json.dumps(res, indent=1))


if __name__ == "__main__" and sys.argv[1:2] != ["--selectivity"]:
    main()


def components(a, lab, u_dir, R):
    """Per component of layers <= R: mean write along u_dir, post-solution gap (recheck - deliver) and pre-solution gap."""
    sel = {k: lab == k for k in ("post_recheck", "post_deliver", "pre_recheck", "pre_deliver")}
    gap = lambda x: ((x[sel["post_recheck"]].mean() - x[sel["post_deliver"]].mean()),
                     (x[sel["pre_recheck"]].mean() - x[sel["pre_deliver"]].mean()))
    out = {}
    for l in range(R + 1):
        out[("attn", l)] = gap(a["attn"][:, l] @ u_dir)
        out[("shexp", l)] = gap(a["shexp"][:, l] @ u_dir)
        pr = np.einsum("nue,e->nu", a["moe"][:, l], u_dir)
        for e in np.unique(a["topk"][:, l]):
            out[(f"exp{e}", l)] = gap((pr * (a["topk"][:, l] == e)).sum(1))
    return out


def selectivity(R=39, k=50):
    """Rank components by post-solution push and by post-minus-pre push; write candidate edit specs."""
    pts = [json.loads(l) for l in (D / "points.jsonl").read_text().splitlines()]
    a = load(D / "acts.bin")
    lab = np.array([p["label"] for p in pts])
    u = np.load(D / "u_dirs.npy")[R]
    comp = components(a, lab, u, R)
    post = sorted(comp, key=lambda c: -comp[c][0])[:k]
    sel = sorted(comp, key=lambda c: -(comp[c][0] - comp[c][1]))[:k]
    tot_post = sum(v[0] for v in comp.values())
    tot_pre = sum(v[1] for v in comp.values())
    print(f"readout L{R}: total gap post {tot_post:.3f}, pre {tot_pre:.3f} (ratio {tot_post / tot_pre:.2f})")
    for name, top in (("top-post", post), ("top-selective", sel)):
        p, q = sum(comp[c][0] for c in top), sum(comp[c][1] for c in top)
        print(f"  {name}: {k} components hold {p / tot_post:.0%} of the post gap and {q / tot_pre:.0%} of the pre gap; "
              f"{sum(c[0].startswith('exp') for c in top)} routed experts, {sum(c[0] == 'attn' for c in top)} attention, "
              f"{sum(c[0] == 'shexp' for c in top)} shared")
        (D / f"spec-{name}-L{R}.json").write_text(json.dumps({"readout": R, "components": [[n, int(l)] for n, l in top]}))
    rng = np.random.default_rng(0)  # control: the same number of components of each kind, picked at random
    keys = list(comp)
    rand = [keys[i] for i in rng.choice(len(keys), k, replace=False)]
    (D / f"spec-random-L{R}.json").write_text(json.dumps({"readout": R, "components": [[n, int(l)] for n, l in rand]}))
    (D / f"spec-top-selective-randdir-L{R}.json").write_text(
        json.dumps({"readout": R, "direction": "random:0", "components": [[n, int(l)] for n, l in sel]}))


if __name__ == "__main__" and len(sys.argv) > 1 and sys.argv[1] == "--selectivity":
    selectivity(int(sys.argv[2]) if len(sys.argv) > 2 else 39)
