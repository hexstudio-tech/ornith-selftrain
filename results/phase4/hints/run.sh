#!/bin/bash
# Phase 4, hint experiment, step A (docs/PHASE4E.md §3): the errors of the LoRA's first exam run, with and without hints.
# Waits for the exam (unit ornith-train). Same model and config as the run that made the errors. Run it again to resume.
cd "$(dirname "$0")/../../.."
while systemctl --user is-active -q ornith-train; do sleep 60; done
N=$(python3 -c "import json,sys; print(len(json.load(open(sys.argv[1]))['tasks']))" "$(ls results/Ornith-fast__p4s-lora-9k-b/*/results.json | tail -1)")
[ "$N" = 18 ] || { echo "the second exam run is not complete ($N/18 tasks): run results/phase4/small/train.sh first"; exit 1; }
L=p4e-hints-a; last=$(ls -d results/Ornith-fast__$L/*/ 2>/dev/null | tail -1); R=
[ -f "${last}results.json" ] && R="--resume $last"
BENCH=scripts/hint_repair.py BENCH_ARGS="--hints results/phase4/hints/exam-a.json --source $(ls -d results/Ornith-fast__p4s-lora-9k-a/*/ | tail -1) --samples 3 $R" \
  scripts/run_config.sh $L -ncmoe 40 -ctk f16 -ctv f16 --reasoning-budget 9000 \
  --reasoning-budget-message $'\n\nTime is up. Stop thinking and write the final answer now.' --lora results/phase4/small/lora/lora.gguf
