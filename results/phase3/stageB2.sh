#!/bin/bash
# Phase 3, stage B, second round: repeat baseline + best candidate, random control at the SAME scale (0.05)
set -e
cd "$(dirname "$0")/../.."
MSG=$'\n\nTime is up. Stop thinking and write the final answer now.'
P2=(-ctk f16 -ctv f16 --reasoning-budget 12000 --reasoning-budget-message "$MSG")
V=results/phase3/vectors/deliver-mean-all.gguf; R=results/phase3/vectors/random-0.gguf
b() { TASKS_DIR=bench/overthink scripts/run_config.sh "$@"; }
b p3dev-base "${P2[@]}"
b p3dev-mid-s0.05 "${P2[@]}" --control-vector-scaled $V:0.05 --control-vector-layer-range 10 25
b p3dev-mid-random-s0.05 "${P2[@]}" --control-vector-scaled $R:0.05 --control-vector-layer-range 10 25
python3 scripts/phase3_stats.py results/Ornith-fast__p3dev-*/*/
