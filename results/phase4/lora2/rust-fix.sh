#!/bin/bash
# Phase 4, LoRA 2: the 12 Rust tasks of bench/exam3 again, after the stubs got the derives the tests need
# (docs/PHASE4F.md). LoRA 2 and base alternate, 2 runs each, labels p4m-{lora2,base}-rustfix-exam3-{a,b}.
cd "$(dirname "$0")/../../.."
export SETS=exam3 ONLY=$(ls bench/exam3 | grep '^rust-' | paste -sd,)
for r in a b; do
  RUNS=$r scripts/measure.sh lora2-rustfix results/phase4/lora2/lora/lora.gguf || exit 1
  RUNS=$r scripts/measure.sh base-rustfix || exit 1
done
