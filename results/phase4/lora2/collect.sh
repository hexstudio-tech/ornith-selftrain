#!/bin/bash
# Phase 4, LoRA 2, step B2 (docs/PHASE4E.md §3): the 43 Rust training tasks never used before, 3 samples, 2 attempts.
# Waits for repairs.sh (unit ornith-repairs). Same base model and config. Run it again to resume.
# -ncmoe 33 (the source run had 40) only moves layers to the GPU for speed: needs llama-35b.service stopped.
# Ends with the LoRA 2 data: the 42 examples of LoRA 1 + the repairs + these, at most 3 new ones per task.
cd "$(dirname "$0")/../../.."
while systemctl --user is-active -q ornith-repairs; do sleep 60; done
D=results/phase4/lora2
REP=$(ls -d results/Ornith-fast__p4e-repairs/*/ | tail -1)
N=$(python3 -c "import json,sys; print(len(json.load(open(sys.argv[1]))['tasks']))" "${REP}results.json")
[ "$N" = 30 ] || { echo "the repairs are not complete ($N/30): run $D/repairs.sh first"; exit 1; }
L=p4e-rust; last=$(ls -d results/Ornith-fast__$L/*/ 2>/dev/null | tail -1); R=
[ -f "${last}results.json" ] && R="--resume $last"
TASKS_DIR=bench/phase4 BENCH_ARGS="--samples 3 --tasks $(paste -sd, $D/rust-tasks.txt) $R" \
  scripts/run_config.sh $L -ncmoe 33 -ctk f16 -ctv f16 --reasoning-budget 9000 \
  --reasoning-budget-message $'\n\nTime is up. Stop thinking and write the final answer now.' || exit 1
python3 scripts/build_sft.py "$REP" "$(ls -d results/Ornith-fast__$L/*/ | tail -1)" --keep results/phase4/small/sft.jsonl --out $D/sft.jsonl
