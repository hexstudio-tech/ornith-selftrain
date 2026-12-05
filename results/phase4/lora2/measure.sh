#!/bin/bash
# Phase 4, LoRA 2, step D: waits for train.sh (unit ornith-lora2) to finish every step, then scripts/measure.sh
# on the 20 new tasks only (bench/exam3), 2 runs. The other benchmarks come later, for the final comparison.
cd "$(dirname "$0")/../../.."
while systemctl --user is-active -q ornith-lora2; do sleep 60; done
awk '/^step /{split($2, s, "/")} END{exit !(s[1] > 0 && s[1] == s[2])}' results/phase4/lora2/train.log || { echo "the training did not finish: run results/phase4/lora2/train.sh"; exit 1; }
SETS=exam3 scripts/measure.sh lora2 results/phase4/lora2/lora/lora.gguf
