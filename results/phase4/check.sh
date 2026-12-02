#!/bin/bash
# Phase 4 task validation (reference passes, stub fails). CPU only, no GPU.
# Waits for phase-3b stage C so CPU load does not skew its timings; then runs at lowest priority and with
# 3 build jobs, so a llama-server started meanwhile (MoE experts on CPU, -t 6 of 12 threads) keeps its speed.
cd "$(dirname "$0")/../.."
while pgrep -f phase3b/stageC.sh >/dev/null; do sleep 300; done
export CARGO_BUILD_JOBS=3
for d in phase4 heldout; do
  nice -n 19 ionice -c 3 python3 bench/run.py --tasks-dir bench/$d --check-tasks > results/phase4/check-$d.log 2>&1
done
