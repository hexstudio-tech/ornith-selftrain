#!/bin/bash
# Phase 3, stage C, second candidate: same direction and layers at a weaker scale (0.03), fixed in advance from
# stage A (P(hesitation) 0.334 -> 0.263, perplexity +0.2%), not tuned on the benchmark. Then stage B round 2.
set -e
cd "$(dirname "$0")/../.."
MSG=$'\n\nTime is up. Stop thinking and write the final answer now.'
P2=(-ctk f16 -ctv f16 --reasoning-budget 12000 --reasoning-budget-message "$MSG")
V=results/phase3/vectors/deliver-mean-all.gguf
for i in 1 2; do
  scripts/run_config.sh p3-cvec-mid-s0.03 "${P2[@]}" --control-vector-scaled $V:0.03 --control-vector-layer-range 10 25
done
python3 scripts/phase3_stats.py results/Ornith-fast__budget12k-kvf16/*/ results/Ornith-fast__p3-cvec-*/*/
results/phase3/stageB2.sh > results/phase3/stageB2.log 2>&1
