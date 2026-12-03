#!/usr/bin/env python3
"""Phase 4: train a LoRA for Ornith 35B on an 8 GB GPU by streaming the model layer by layer from the SSD.

The original bf16 weights (72 GB) never fit anywhere at once. For each batch: forward through layer 0, 1, ... 39 keeping
on the CPU only what enters each layer, then backward from layer 39 to 0, loading each layer again and recomputing it with
gradients. Only the LoRA (shared expert of every layer + the full-attention projections) lives on the GPU all the time.
Every example of the batch goes through a layer before the next one is read, so a step reads the model twice whatever
the batch size.

  ~/ornith-train-env/bin/python scripts/train_lora_stream.py --self-check     # tiny random model: gradients = plain autograd
  ... train_lora_stream.py --data results/phase4/small/sft.jsonl --out results/phase4/small/lora [--max-steps 1]
Writes lora.gguf (load it with llama-server --lora) and state.pt after every step; run it again to resume.
"""
import argparse
import json
import math
import random
import sys
import time
from pathlib import Path

import torch
import torch.nn.functional as F
import torch.utils.checkpoint
from safetensors import safe_open
from transformers import AutoTokenizer
from transformers.models.qwen3_5_moe.configuration_qwen3_5_moe import Qwen3_5MoeTextConfig
from transformers.models.qwen3_5_moe.modeling_qwen3_5_moe import (
    Qwen3_5MoeDecoderLayer, Qwen3_5MoeRMSNorm, Qwen3_5MoeSparseMoeBlock, Qwen3_5MoeTextRotaryEmbedding)

PRE = "model.language_model."
# HF module -> llama.cpp tensor. The linear-attention projections are left out: llama.cpp reorders their columns.
TARGETS = {"mlp.shared_expert.gate_proj": "ffn_gate_shexp", "mlp.shared_expert.up_proj": "ffn_up_shexp",
           "mlp.shared_expert.down_proj": "ffn_down_shexp", "self_attn.q_proj": "attn_q", "self_attn.k_proj": "attn_k",
           "self_attn.v_proj": "attn_v", "self_attn.o_proj": "attn_output"}


class ChunkedMoe(Qwen3_5MoeSparseMoeBlock):
    """Same result in pieces (experts see one token at a time): the graph of 12,000 tokens x 8 experts does not fit 4 GB."""
    CHUNK = 1024

    def forward(self, x):
        f = super().forward
        return torch.cat([torch.utils.checkpoint.checkpoint(f, c, use_reentrant=False) if torch.is_grad_enabled() else f(c)
                          for c in x.split(self.CHUNK, 1)], 1)


class Streamed:
    def __init__(self, model_dir, device, dtype, rank, scale):
        self.dir, self.device, self.dtype, self.rank, self.scale = Path(model_dir), device, dtype, rank, scale
        cfg = json.loads((self.dir / "config.json").read_text())
        self.cfg = Qwen3_5MoeTextConfig(**cfg.get("text_config", cfg))
        self.cfg._attn_implementation = "sdpa"
        self.cfg._experts_implementation = "eager"
        self.map = json.loads((self.dir / "model.safetensors.index.json").read_text())["weight_map"]
        self.rope = Qwen3_5MoeTextRotaryEmbedding(self.cfg).to(device)
        self.embed = self.read(PRE + "embed_tokens.weight", "cpu")
        self.lora = {}
        g = torch.Generator().manual_seed(0)
        for i in range(self.cfg.num_hidden_layers):
            for name, mod in self.layer(i, weights=False).named_modules():
                if name in TARGETS:
                    a = torch.randn(rank, mod.in_features, generator=g) / math.sqrt(mod.in_features)
                    self.lora[f"{i}.{name}"] = [a.to(device).requires_grad_(),
                                                torch.zeros(mod.out_features, rank, device=device, requires_grad=True)]

    def read(self, name, device=None):
        with safe_open(self.dir / self.map[name], "pt", device=str(device or self.device)) as f:
            return f.get_tensor(name).to(self.dtype)

    def layer(self, i, weights=True):
        with torch.device("meta"):
            layer = Qwen3_5MoeDecoderLayer(self.cfg, i)
        if not weights:
            return layer
        p = f"{PRE}layers.{i}."
        layer.load_state_dict({k[len(p):]: self.read(k) for k in self.map if k.startswith(p)}, strict=True, assign=True)
        layer.requires_grad_(False)
        layer.mlp.__class__ = ChunkedMoe
        for name, mod in layer.named_modules():
            if name in TARGETS:
                a, b = self.lora[f"{i}.{name}"]
                mod.register_forward_hook(
                    lambda m, x, y, a=a, b=b: y + (x[0].to(a.dtype) @ a.T @ b.T * self.scale).to(y.dtype))
        return layer

    def mixer(self, layer, x):  # first half of Qwen3_5MoeDecoderLayer.forward
        h = layer.input_layernorm(x)
        if layer.block_type == "linear_attention":
            return x + layer.linear_attn(hidden_states=h, cache=None, attention_mask=None)
        pos = torch.arange(x.shape[1], device=self.device)[None]
        return x + layer.self_attn(hidden_states=h, attention_mask=None, position_ids=pos, cache=None,
                                   position_embeddings=self.rope(x, pos[None].expand(3, 1, -1)))[0]

    def ffn(self, layer, x):  # second half
        return x + layer.mlp(layer.post_attention_layernorm(x))

    def warm_up(self):
        """The linear-attention kernels tune themselves on first use and need 256 MB for it: do it now, on a short input."""
        x = torch.randn(1, 256, self.cfg.hidden_size, device=self.device, dtype=self.dtype, requires_grad=True)
        self.mixer(self.layer(self.cfg.layer_types.index("linear_attention")), x).sum().backward()
        for a, b in self.lora.values():
            a.grad = b.grad = None

    def head(self, h, ids, start, n_total, grad):
        """Summed loss / n_total on the tokens after the prompt, and its gradient on h. The logits are done in pieces."""
        h = h.to(self.device).requires_grad_(grad)
        with torch.set_grad_enabled(grad):
            x, y = self.norm(h[0, start - 1:-1]), ids[start:].to(self.device)
        xd, total = x.detach().requires_grad_(grad), 0.0
        for k in range(0, len(y), 512):
            with torch.set_grad_enabled(grad):
                loss = F.cross_entropy((xd[k:k + 512] @ self.lm_head.T).float(), y[k:k + 512], reduction="sum") / n_total
            if grad:
                loss.backward()
            total += loss.item()
        if grad:
            x.backward(xd.grad)
        return total, (h.grad.cpu() if grad else None)

    def step(self, batch, grad=True):
        """Forward (and backward) of a batch of (ids, prompt length). Adds to the LoRA gradients, returns the mean loss."""
        n_total = sum(len(ids) - start for ids, start in batch)
        hs = [[F.embedding(ids, self.embed)[None]] for ids, _ in batch]
        for i in range(self.cfg.num_hidden_layers):
            layer = self.layer(i)
            with torch.no_grad():
                for h in hs:
                    h.append(self.ffn(layer, self.mixer(layer, h[-1].to(self.device))).cpu())
            del layer
        self.norm = Qwen3_5MoeRMSNorm(self.cfg.hidden_size, eps=self.cfg.rms_norm_eps)
        self.norm.weight = torch.nn.Parameter(self.read(PRE + "norm.weight"), requires_grad=False)
        self.lm_head = self.read("lm_head.weight")
        out = [self.head(h.pop(), ids, start, n_total, grad) for h, (ids, start) in zip(hs, batch)]
        del self.lm_head
        if grad:
            grads = [g for _, g in out]
            for i in reversed(range(self.cfg.num_hidden_layers)):
                layer = self.layer(i)
                for e, h in enumerate(hs):  # in two halves: the experts' 1.6 GB leave the GPU before the attention graph
                    with torch.no_grad():
                        x = self.mixer(layer, h[-1].to(self.device))
                    self.ffn(layer, x.requires_grad_()).backward(grads[e].to(self.device))
                    grads[e] = x.grad.cpu()
                layer.mlp = x = None
                for e, h in enumerate(hs):
                    x = h.pop().to(self.device).requires_grad_()
                    self.mixer(layer, x).backward(grads[e].to(self.device))
                    grads[e] = x.grad.cpu()
                del layer
        return sum(loss for loss, _ in out)

    def save_gguf(self, path):
        sys.path.insert(0, str(Path.home() / "llama.cpp/gguf-py"))
        from gguf import GGUFWriter
        w = GGUFWriter(str(path), "qwen35moe")
        w.add_type("adapter")
        w.add_string("adapter.type", "lora")  # no adapter.lora.alpha: the scale is already inside B
        for key, (a, b) in self.lora.items():
            i, name = key.split(".", 1)
            w.add_tensor(f"blk.{i}.{TARGETS[name]}.weight.lora_a", a.detach().float().cpu().numpy())
            w.add_tensor(f"blk.{i}.{TARGETS[name]}.weight.lora_b", (b.detach() * self.scale).float().cpu().numpy())
        w.write_header_to_file()
        w.write_kv_data_to_file()
        w.write_tensors_to_file()
        w.close()


def load_data(path, model_dir, template, max_tokens):
    tok = AutoTokenizer.from_pretrained(model_dir)
    assert len(tok) > 200_000, f"tokenizer incomplete ({len(tok)} tokens): is the download finished?"
    data, dropped = [], []
    for line in Path(path).read_text().splitlines():
        e = json.loads(line)
        # preserve_thinking: llama-server renders past replies with an empty <think> block; same text, checked on /apply-template
        prompt = tok.apply_chat_template(e["messages"], chat_template=template, tokenize=False, add_generation_prompt=True,
                                         preserve_thinking=True)
        assert prompt.endswith("<think>\n"), prompt[-80:]
        start = tok(prompt, add_special_tokens=False)["input_ids"]
        answer = tok(f"{e['reasoning']}\n</think>\n\n{e['reply']}<|im_end|>", add_special_tokens=False)["input_ids"]
        if len(start) + len(answer) > max_tokens:
            dropped.append((e["task"], len(start) + len(answer)))
        else:
            data.append((torch.tensor(start + answer), len(start)))
    print(f"{len(data)} examples, {sum(len(i) for i, _ in data)} tokens, longest {max(len(i) for i, _ in data)}; "
          f"dropped as too long: {dropped}", flush=True)
    return data


def train(a):
    torch.backends.cuda.matmul.allow_tf32 = True
    data = load_data(a.data, a.model, Path(a.template).read_text(), a.max_tokens)
    m = Streamed(a.model, "cuda", torch.bfloat16, a.rank, a.scale)
    m.warm_up()
    params = [p for ab in m.lora.values() for p in ab]
    print(f"LoRA: {len(m.lora)} matrices, {sum(p.numel() for p in params) / 1e6:.1f}M parameters", flush=True)
    opt = torch.optim.AdamW(params, lr=a.lr, weight_decay=0.0)
    plan = []
    for epoch in range(a.epochs):
        order = list(range(len(data)))
        random.Random(epoch).shuffle(order)
        plan += [order[k:k + a.batch] for k in range(0, len(order), a.batch)]
    out, done = Path(a.out), 0
    out.mkdir(parents=True, exist_ok=True)
    if (out / "state.pt").exists():
        s = torch.load(out / "state.pt", map_location="cuda")
        done = s["done"]
        for k, ab in s["lora"].items():
            for p, v in zip(m.lora[k], ab):
                p.data.copy_(v)
        opt.load_state_dict(s["opt"])
        print(f"resuming after step {done}", flush=True)
    for n, idx in enumerate(plan[:a.max_steps or None]):
        if n < done:
            continue
        t0 = time.time()
        lr = a.lr * min(1, (n + 1) / 3) * max(0.1, 1 - n / len(plan))
        for g in opt.param_groups:
            g["lr"] = lr
        loss = m.step([data[j] for j in idx])
        norm = torch.nn.utils.clip_grad_norm_(params, 1.0).item()
        if not (math.isfinite(loss) and math.isfinite(norm)):
            sys.exit(f"step {n + 1}: loss {loss}, gradient norm {norm}: stopping, the last good state is kept")
        if n == 0 and loss > 2:  # these are the model's own traces: a healthy start is well below 1
            sys.exit(f"first loss {loss:.2f}: the weights or the prompt format are wrong, not training")
        opt.step()
        opt.zero_grad()
        tmp = out / "state.tmp"
        torch.save({"done": n + 1, "lora": {k: [p.detach() for p in ab] for k, ab in m.lora.items()}, "opt": opt.state_dict()}, tmp)
        tmp.replace(out / "state.pt")
        print(f"step {n + 1}/{len(plan)}  loss {loss:.4f}  grad {norm:.3f}  lr {lr:.1e}  {time.time() - t0:.0f}s  "
              f"GPU peak {torch.cuda.max_memory_allocated() / 1e9:.1f} GB", flush=True)
    m.save_gguf(out / "lora.gguf")
    print("wrote", out / "lora.gguf")


def self_check():
    ChunkedMoe.CHUNK = 16  # shorter than the test sequences, so the pieces are tested too
    import tempfile

    from safetensors.torch import save_file
    from transformers.models.qwen3_5_moe.modeling_qwen3_5_moe import Qwen3_5MoeForCausalLM
    torch.manual_seed(0)
    c = dict(vocab_size=97, hidden_size=32, num_hidden_layers=4, num_attention_heads=4, num_key_value_heads=2, head_dim=16,
             moe_intermediate_size=16, shared_expert_intermediate_size=16, num_experts=6, num_experts_per_tok=2,
             linear_num_key_heads=2, linear_num_value_heads=4, linear_key_head_dim=8, linear_value_head_dim=8,
             layer_types=["linear_attention"] * 3 + ["full_attention"], pad_token_id=None, tie_word_embeddings=False,
             rope_parameters={"rope_type": "default", "rope_theta": 1e4, "partial_rotary_factor": 0.5,
                              "mrope_section": [2, 1, 1], "mrope_interleaved": True})
    cfg = Qwen3_5MoeTextConfig(**c)
    cfg._attn_implementation = "sdpa"
    cfg._experts_implementation = "eager"
    ref = Qwen3_5MoeForCausalLM(cfg).float().eval()
    batch = [(torch.randint(0, 97, (70,)), 10), (torch.randint(0, 97, (33,)), 5)]
    with tempfile.TemporaryDirectory() as d:
        sd = {k.replace("model.", PRE, 1) if k.startswith("model.") else k: v.contiguous().clone() for k, v in ref.state_dict().items()}
        save_file(sd, f"{d}/m.safetensors")
        Path(d, "config.json").write_text(json.dumps(c))
        Path(d, "model.safetensors.index.json").write_text(json.dumps({"weight_map": dict.fromkeys(sd, "m.safetensors")}))
        m = Streamed(d, "cpu", torch.float32, 4, 2.0)
        for _, b in m.lora.values():
            b.data.normal_(std=0.05)
        loss = m.step(batch)
        # the same LoRA on the plain model, plain autograd
        pairs = {}
        for key, (a, b) in m.lora.items():
            pairs[key] = a2, b2 = [p.detach().clone().requires_grad_() for p in (a, b)]
            i, name = key.split(".", 1)
            ref.model.layers[int(i)].get_submodule(name).register_forward_hook(
                lambda mod, x, y, a=a2, b=b2: y + x[0] @ a.T @ b.T * 2.0)
        n = sum(len(i) - s for i, s in batch)
        want = sum(F.cross_entropy(ref(input_ids=i[None]).logits[0, s - 1:-1], i[s:], reduction="sum") for i, s in batch) / n
        want.backward()
        assert abs(loss - want.item()) < 1e-5, (loss, want.item())
        for key in pairs:
            for p, q in zip(m.lora[key], pairs[key]):
                assert q.grad.abs().max() > 0 and torch.allclose(p.grad, q.grad, atol=1e-6, rtol=1e-3), key
        m.save_gguf(f"{d}/lora.gguf")
    print(f"self-check ok: loss {loss:.5f} and the gradients of {len(pairs)} LoRA pairs match plain autograd")


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--self-check", action="store_true")
    ap.add_argument("--data")
    ap.add_argument("--out")
    ap.add_argument("--model", default=str(Path.home() / "models/ornith-35b-hf"))
    ap.add_argument("--template", default=str(Path.home() / "ornith/ornith-35b-template.jinja"))
    ap.add_argument("--rank", type=int, default=16)
    ap.add_argument("--scale", type=float, default=2.0)
    ap.add_argument("--lr", type=float, default=1e-4)
    ap.add_argument("--epochs", type=int, default=3)
    ap.add_argument("--batch", type=int, default=4)
    ap.add_argument("--max-tokens", type=int, default=14000)
    ap.add_argument("--max-steps", type=int, default=0)
    args = ap.parse_args()
    self_check() if args.self_check else train(args)
