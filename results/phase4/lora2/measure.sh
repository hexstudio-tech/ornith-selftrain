#!/bin/bash
# Phase 4, LoRA 2, step D: waits for train.sh (unit ornith-lora2) to finish every step, then scripts/measure.sh.
cd "$(dirname "$0")/../../.."
while systemctl --user is-active -q ornith-lora2; do sleep 60; done
grep -q '^step \([0-9]*\)/\1 ' results/phase4/lora2/train.log || { echo "the training did not finish: run results/phase4/lora2/train.sh"; exit 1; }
scripts/measure.sh lora2 results/phase4/lora2/lora/lora.gguf
