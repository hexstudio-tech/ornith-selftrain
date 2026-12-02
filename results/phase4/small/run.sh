#!/bin/bash
# Phase 4, small experiment (docs/PHASE4S.md), step 1: base model at a 9k budget.
#   exam  = bench/tasks (17 tasks + bash-prune-snapshots), 2 runs, never trained on
#   train = the 20 tasks of tasks.txt, 4 samples each
# Run it again after an interruption: every part resumes where it stopped.
# -ncmoe 40 (not 36) leaves room on the GPU for the everyday llama-35b.service.
cd "$(dirname "$0")/../../.."
if pgrep -f "bench/run.py --base-url" >/dev/null; then echo "another benchmark is running"; exit 1; fi
MSG=$'\n\nTime is up. Stop thinking and write the final answer now.'
part() {  # label, tasks dir, extra bench/run.py args
  local last; last=$(ls -d "results/Ornith-fast__$1"/*/ 2>/dev/null | tail -1)
  [ -f "${last}results.json" ] && set -- "$1" "$2" "$3 --resume $last"
  TASKS_DIR=$2 BENCH_ARGS=$3 scripts/run_config.sh "$1" -ncmoe 40 -ctk f16 -ctv f16 \
    --reasoning-budget 9000 --reasoning-budget-message "$MSG"
}
part p4s-exam-9k-a bench/tasks ""
part p4s-exam-9k-b bench/tasks ""
part p4s-train-9k bench/phase4 "--samples 4 --tasks $(paste -sd, results/phase4/small/tasks.txt)"
python3 scripts/phase4_export.py results/Ornith-fast__p4s-train-9k/*/ --out results/phase4/small/train.jsonl
