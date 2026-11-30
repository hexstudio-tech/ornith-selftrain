#!/usr/bin/env bash
# Phase 3 stage A, sweep 3: layer ranges x small scales, perplexity on human-written text only (ppl.txt v2).
cd "$(dirname "$0")/../.."
V=results/phase3/vectors/deliver-mean-all.gguf
R=results/phase3/vectors/random-0.gguf
C=(-ncmoe 40 -ctk f16 -ctv f16)
p() { RUN=probe scripts/run_config.sh "$@"; }
p A-base "${C[@]}"
for s in 0.03 0.05 0.07; do p A-mid-s$s "${C[@]}" --control-vector-scaled $V:$s --control-vector-layer-range 10 25; done
for s in 0.05 0.1; do p A-late-s$s "${C[@]}" --control-vector-scaled $V:$s --control-vector-layer-range 20 35; done
for s in 0.05 0.1; do p A-early-s$s "${C[@]}" --control-vector-scaled $V:$s --control-vector-layer-range 1 12; done
for s in 0.02 0.04; do p A-all-s$s "${C[@]}" --control-vector-scaled $V:$s --control-vector-layer-range 1 39; done
p A-mid-random-s0.05 "${C[@]}" --control-vector-scaled $R:0.05 --control-vector-layer-range 10 25
p A-all-random-s0.04 "${C[@]}" --control-vector-scaled $R:0.04 --control-vector-layer-range 1 39
python3 scripts/phase3_probe.py --summary
