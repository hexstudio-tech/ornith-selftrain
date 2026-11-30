#!/usr/bin/env bash
# Phase 3 stage A, sweep 1: order of magnitude of the scale (unit-norm direction), middle layers 10-25.
cd "$(dirname "$0")/../.."
V=results/phase3/vectors/deliver-mean-all.gguf
C=(-ncmoe 40 -ctk f16 -ctv f16)
RUN=probe scripts/run_config.sh A-base "${C[@]}"
for s in 2 4 8 16; do
  RUN=probe scripts/run_config.sh A-mid-s$s "${C[@]}" --control-vector-scaled $V:$s --control-vector-layer-range 10 25
done
python3 scripts/phase3_probe.py --summary
