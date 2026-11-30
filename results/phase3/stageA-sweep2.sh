#!/usr/bin/env bash
# Phase 3 stage A, sweep 2: scales below 1 (sweep 1 showed scale >= 2 on layers 10-25 destroys the model).
cd "$(dirname "$0")/../.."
V=results/phase3/vectors/deliver-mean-all.gguf
R=results/phase3/vectors/random-0.gguf
C=(-ncmoe 40 -ctk f16 -ctv f16)
for s in 0.05 0.1 0.2 0.4; do
  RUN=probe scripts/run_config.sh A-mid-s$s "${C[@]}" --control-vector-scaled $V:$s --control-vector-layer-range 10 25
done
for s in 0.1 0.4; do
  RUN=probe scripts/run_config.sh A-mid-random-s$s "${C[@]}" --control-vector-scaled $R:$s --control-vector-layer-range 10 25
done
python3 scripts/phase3_probe.py --summary
