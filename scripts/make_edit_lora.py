#!/usr/bin/env python3
"""Phase 3b: write a directional weight edit as a rank-1 LoRA adapter, per component.

For a component that writes W·x into the residual stream (a routed expert's slice of ffn_down_exps, the shared
expert's ffn_down_shexp, or the attention output ssm_out / attn_output), removing the direction u from what it writes is
    W' = W - u (uᵀ W)          (the "directional ablation" of the MIT article, here per component)
which is rank 1: B = -u, A = uᵀW. llama.cpp applies LoRA per routed expert (build_lora_mm_id), so the edit runs with
    --lora-scaled ADAPTER.gguf:ALPHA      (ALPHA = 1: full removal, 0.5: half, 0: no change)
without rewriting the 22 GB model; llama-export-lora can merge it into the weights at the end.

  PYTHONPATH=~/llama.cpp/gguf-py python3 scripts/make_edit_lora.py --spec results/phase3b/edit-top.json --out X.gguf
spec: {"readout": 27, "components": [["exp17", 12], ["shexp", 20], ["attn", 15], ...]}  (names as in analysis.json)
      optional "direction": "random:SEED" for the control (a random unit direction instead of u).
"""
import argparse
import json
from pathlib import Path

import numpy as np
from gguf import GGUFReader, GGUFWriter
from gguf.quants import dequantize

ROOT = Path(__file__).resolve().parent.parent
MODEL = Path.home() / "models/ornith-35b/Ornith-1.5-35B-A3B-Q4_K_M.gguf"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--spec", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--model", default=str(MODEL))
    a = ap.parse_args()
    spec = json.loads(Path(a.spec).read_text())
    U = np.load(ROOT / "results/phase3b/u_dirs.npy")
    u = U[spec["readout"]].astype(np.float64)
    if spec.get("direction", "").startswith("random:"):
        rng = np.random.default_rng(int(spec["direction"].split(":")[1]))
        u = rng.standard_normal(u.shape)
    u /= np.linalg.norm(u)

    r = GGUFReader(a.model)
    T = {t.name: t for t in r.tensors}
    by_tensor = {}
    for name, layer in spec["components"]:
        if name.startswith("exp"):
            key = f"blk.{layer}.ffn_down_exps.weight"
            by_tensor.setdefault(key, []).append(int(name[3:]))
        elif name == "shexp":
            by_tensor[f"blk.{layer}.ffn_down_shexp.weight"] = None
        else:  # attention output: DeltaNet layers use ssm_out, full-attention layers attn_output
            key = f"blk.{layer}.ssm_out.weight"
            by_tensor[key if key in T else f"blk.{layer}.attn_output.weight"] = None

    w = GGUFWriter(a.out, "qwen35moe")
    w.add_type("adapter")
    w.add_string("adapter.type", "lora")  # no adapter.lora.alpha: the --lora-scaled value is the scale itself
    n_rows = 0
    for key, experts in sorted(by_tensor.items()):
        t = T[key]
        W = dequantize(t.data, t.tensor_type).astype(np.float32)  # experts: [256, out=2048, in=512]; 2D: [out, in]
        if experts is None:
            A = (u @ W)[None, :]  # [1, in]
            B = -u[:, None]  # [out, 1]
            ok = np.linalg.norm(u @ (W + B @ A)) / np.linalg.norm(u @ W)
            n_rows += 1
        else:
            n_exp, n_out, n_in = W.shape
            A = np.zeros((n_exp, 1, n_in), np.float32)
            B = np.zeros((n_exp, n_out, 1), np.float32)
            for e in experts:
                A[e, 0] = u @ W[e]
                B[e, :, 0] = -u
            e = experts[0]
            ok = np.linalg.norm(u @ (W[e] + B[e] @ A[e])) / np.linalg.norm(u @ W[e])
            n_rows += len(experts)
        assert ok < 1e-4, f"{key}: the edit does not remove u ({ok:.2e})"  # self-check: u·W' = 0
        w.add_tensor(key + ".lora_a", A.astype(np.float32))
        w.add_tensor(key + ".lora_b", B.astype(np.float32))
    w.write_header_to_file()
    w.write_kv_data_to_file()
    w.write_tensors_to_file()
    w.close()
    along = "a RANDOM direction" if spec.get("direction") else f"u at layer {spec['readout']}"
    print(f"wrote {a.out}: {len(by_tensor)} tensors, {n_rows} components edited along {along}")


if __name__ == "__main__":
    main()
