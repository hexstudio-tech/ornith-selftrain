#!/bin/bash
# Phase 4, LoRA 2, step B (docs/PHASE4E.md §3): more repairs on the training tasks, from the model's own errors, no hints.
# Base model, same config as the run that made the errors (p4s-train-9k). Run it again to resume.
# -ncmoe 33 (the source run had 40) only moves layers to the GPU for speed: needs llama-35b.service stopped.
# repairs.json: its samples never solved, without rust-clock__s4 (our parser misread the reply, not a coding error).
cd "$(dirname "$0")/../../.."
D=results/phase4/lora2; L=p4e-repairs; last=$(ls -d results/Ornith-fast__$L/*/ 2>/dev/null | tail -1); R=
[ -f "${last}results.json" ] && R="--resume $last"
TASKS_DIR=bench/phase4 BENCH=scripts/hint_repair.py \
  BENCH_ARGS="--hints $D/repairs.json --source $(ls -d results/Ornith-fast__p4s-train-9k/*/ | tail -1) --arms plain --samples 1 --attempts 3 $R" \
  scripts/run_config.sh $L -ncmoe 33 -ctk f16 -ctv f16 --reasoning-budget 9000 \
  --reasoning-budget-message $'\n\nTime is up. Stop thinking and write the final answer now.' || exit 1
python3 scripts/build_sft.py "$(ls -d results/Ornith-fast__$L/*/ | tail -1)" --keep results/phase4/small/sft.jsonl --out $D/sft.jsonl
