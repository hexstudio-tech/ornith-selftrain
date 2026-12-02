#!/usr/bin/env python3
"""Phase 3b: read the binary written by scripts/act_dump.cpp.

  python3 scripts/acts.py FILE.bin     # self-check: each layer's writes add up to the change of the residual stream
"""
import sys

import numpy as np


def load(path):
    """-> dict of arrays, N = prompts: l_out/attn/shexp [N, L, E] float32, moe [N, L, U, E] float32, topk [N, L, U] int32."""
    raw = np.fromfile(path, dtype=np.uint8)
    L, E, U, _ = (int(x) for x in np.frombuffer(raw[:16], dtype=np.int32))  # python ints: sizes exceed int32
    per_layer = (3 * E + U * E + U) * 4
    body = raw[16:]
    n = body.size // (L * per_layer)
    assert body.size == n * L * per_layer, "truncated file"
    rec = body.reshape(n, L, per_layer)
    f = lambda a, b: np.ascontiguousarray(rec[:, :, a * 4:b * 4]).view(np.float32)
    out = {"l_out": f(0, E), "attn": f(E, 2 * E), "shexp": f(2 * E, 3 * E),
           "moe": f(3 * E, 3 * E + U * E).reshape(n, L, U, E),
           "topk": np.ascontiguousarray(rec[:, :, (3 * E + U * E) * 4:]).view(np.int32)}
    return out


def self_check(a):
    d = a["l_out"][:, 1:] - a["l_out"][:, :-1]
    s = a["attn"][:, 1:] + a["shexp"][:, 1:] + a["moe"][:, 1:].sum(2)
    rel = np.linalg.norm(d - s, axis=-1) / np.linalg.norm(d, axis=-1)
    print(f"{a['l_out'].shape[0]} prompts, {a['l_out'].shape[1]} layers; residual-update error: "
          f"median {np.median(rel):.2e}, max {rel.max():.2e}")
    assert np.median(rel) < 1e-2, "the layer writes do not add up to the residual update"
    assert ((a["topk"] >= 0) & (a["topk"] < 256)).all()
    print("norm of l_out by layer:", np.round(np.linalg.norm(a["l_out"], axis=-1).mean(0)[::5], 1))


if __name__ == "__main__":
    self_check(load(sys.argv[1]))
