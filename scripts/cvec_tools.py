#!/usr/bin/env python3
"""Phase 3 helpers for control-vector GGUF files (llama-cvector-generator format: tensors direction.<layer>).

  PYTHONPATH=~/llama.cpp/gguf-py python3 scripts/cvec_tools.py cosine A.gguf B.gguf   # per-layer stability
  PYTHONPATH=~/llama.cpp/gguf-py python3 scripts/cvec_tools.py random SRC.gguf OUT.gguf [seed]
      # random directions with the same per-layer norm as SRC: the negative control
"""
import sys

import numpy as np
from gguf import GGUFReader, GGUFWriter


def load(path):
    r = GGUFReader(path)
    return {int(t.name.split(".")[1]): np.array(t.data, dtype=np.float32) for t in r.tensors if t.name.startswith("direction.")}


def cosine(a, b):
    A, B = load(a), load(b)
    cos = {l: float(A[l] @ B[l] / (np.linalg.norm(A[l]) * np.linalg.norm(B[l]))) for l in sorted(A)}
    for l, c in cos.items():
        print(f"layer {l:2d}  cos {c:+.3f}  {'#' * max(0, int(c * 40))}")
    return cos


def random_like(src, out, seed=0):
    rng = np.random.default_rng(seed)
    w = GGUFWriter(out, "controlvector")
    w.add_string("controlvector.model_hint", "qwen35moe")
    S = load(src)
    w.add_uint32("controlvector.layer_count", len(S))
    for l, v in sorted(S.items()):
        x = rng.standard_normal(v.shape).astype(np.float32)
        w.add_tensor(f"direction.{l}", x * (np.linalg.norm(v) / np.linalg.norm(x)))
    w.write_header_to_file()
    w.write_kv_data_to_file()
    w.write_tensors_to_file()
    w.close()
    R = load(out)
    assert all(abs(np.linalg.norm(R[l]) - np.linalg.norm(S[l])) < 1e-3 for l in S)  # same norms
    print(f"wrote {out}: {len(R)} random layers")


if __name__ == "__main__":
    cmd, *args = sys.argv[1:]
    if cmd == "cosine":
        cosine(*args)
    elif cmd == "random":
        random_like(args[0], args[1], int(args[2]) if len(args) > 2 else 0)
    else:
        sys.exit(__doc__)
