#!/bin/bash
# Phase 3, stage C, extra checks: random vector on the benchmark (does ANY push hurt?), and a weaker real vector (0.015).
set -e
cd "$(dirname "$0")/../.."
MSG=$'\n\nTime is up. Stop thinking and write the final answer now.'
P2=(-ctk f16 -ctv f16 --reasoning-budget 12000 --reasoning-budget-message "$MSG")
V=results/phase3/vectors/deliver-mean-all.gguf; R=results/phase3/vectors/random-0.gguf
scripts/run_config.sh p3-cvec-mid-random-s0.03 "${P2[@]}" --control-vector-scaled $R:0.03 --control-vector-layer-range 10 25
for i in 1 2; do
  scripts/run_config.sh p3-cvec-mid-s0.015 "${P2[@]}" --control-vector-scaled $V:0.015 --control-vector-layer-range 10 25
done
python3 scripts/phase3_stats.py results/Ornith-fast__budget12k-kvf16/*/ results/Ornith-fast__p3-cvec-*/*/
