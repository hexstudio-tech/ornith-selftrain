#!/usr/bin/env bash
# Phase 3 stage B: generation on the dev set (bench/overthink, 21 tasks never used in the benchmark),
# phase-2 reference config + the stage-A candidates + a random control at the strongest scale.
cd "$(dirname "$0")/../.."
MSG=$'\n\nTime is up. Stop thinking and write the final answer now.'
P2=(-ctk f16 -ctv f16 --reasoning-budget 12000 --reasoning-budget-message "$MSG")
V=results/phase3/vectors/deliver-mean-all.gguf
R=results/phase3/vectors/random-0.gguf
b() { TASKS_DIR=bench/overthink scripts/run_config.sh "$@"; }
b p3dev-base      "${P2[@]}"
b p3dev-mid-s0.05 "${P2[@]}" --control-vector-scaled $V:0.05 --control-vector-layer-range 10 25
b p3dev-mid-s0.07 "${P2[@]}" --control-vector-scaled $V:0.07 --control-vector-layer-range 10 25
b p3dev-all-s0.04 "${P2[@]}" --control-vector-scaled $V:0.04 --control-vector-layer-range 1 39
b p3dev-mid-random-s0.07 "${P2[@]}" --control-vector-scaled $R:0.07 --control-vector-layer-range 10 25
python3 scripts/phase3_stats.py results/Ornith-fast__p3dev-*/*/
