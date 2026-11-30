#!/bin/bash
# Phase 3, stage C: the candidate (layers 10-25, scale 0.05) on the 17-task benchmark, 2 runs,
# compared with the phase-2 runs in results/Ornith-fast__budget12k-kvf16/. Then stage B round 2.
set -e
cd "$(dirname "$0")/../.."
MSG=$'\n\nTime is up. Stop thinking and write the final answer now.'
P2=(-ctk f16 -ctv f16 --reasoning-budget 12000 --reasoning-budget-message "$MSG")
V=results/phase3/vectors/deliver-mean-all.gguf
for i in 1 2; do
  scripts/run_config.sh p3-cvec-mid-s0.05 "${P2[@]}" --control-vector-scaled $V:0.05 --control-vector-layer-range 10 25
done
python3 scripts/phase3_stats.py results/Ornith-fast__budget12k-kvf16/*/ results/Ornith-fast__p3-cvec-mid-s0.05/*/
results/phase3/stageB2.sh > results/phase3/stageB2.log 2>&1
