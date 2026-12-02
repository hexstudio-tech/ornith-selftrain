#!/bin/bash
# Phase 3b, stage C: the weight edit (top-post components, readout layer 39) on the 17-task benchmark, phase-2 config.
# Two strengths x 2 runs, plus 1 run of the random-components control. Compare with results/Ornith-fast__budget12k-kvf16/.
cd "$(dirname "$0")/../.."
MSG=$'\n\nTime is up. Stop thinking and write the final answer now.'
P2=(-ctk f16 -ctv f16 --reasoning-budget 12000 --reasoning-budget-message "$MSG")
A=results/phase3b/adapters
for i in 1 2; do scripts/run_config.sh p3b-edit-post39-a0.5 "${P2[@]}" --lora-scaled $A/top-post-L39.gguf:0.5; done
for i in 1 2; do scripts/run_config.sh p3b-edit-post39-a1 "${P2[@]}" --lora-scaled $A/top-post-L39.gguf:1; done
scripts/run_config.sh p3b-edit-random39-a1 "${P2[@]}" --lora-scaled $A/random-L39.gguf:1
python3 scripts/phase3_stats.py results/Ornith-fast__budget12k-kvf16/*/ results/Ornith-fast__p3-cvec-mid-s0.015/*/ results/Ornith-fast__p3b-*/*/
