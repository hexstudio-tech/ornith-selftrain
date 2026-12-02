#!/bin/bash
# Phase 4, small experiment, steps 2-3 (docs/PHASE4S.md): teach the tasks without a usable solution, then build the data.
#   round 1: 2 samples with up to 5 attempts, each one seeing the compiler/test errors of the previous one
#   round 2: on what is still unsolved, 4 samples that see the reference solution (--hint), up to 3 attempts
# Waits for run.sh (unit ornith-small). Run it again after an interruption: every part resumes.
cd "$(dirname "$0")/../../.."
while systemctl --user is-active -q ornith-small; do sleep 60; done
TRAIN=$(ls -d results/Ornith-fast__p4s-train-9k/*/ | tail -1)
N=$(python3 -c "import json,sys; print(len(json.load(open(sys.argv[1]))['tasks']))" "${TRAIN}results.json")
[ "$N" = 80 ] || { echo "step 1 is not complete ($N/80 samples): run results/phase4/small/run.sh first"; exit 1; }
MSG=$'\n\nTime is up. Stop thinking and write the final answer now.'
part() {  # label, extra bench/run.py args
  local last; last=$(ls -d "results/Ornith-fast__$1"/*/ 2>/dev/null | tail -1)
  [ -f "${last}results.json" ] && set -- "$1" "$2 --resume $last"
  TASKS_DIR=bench/phase4 BENCH_ARGS=$2 scripts/run_config.sh "$1" -ncmoe 40 -ctk f16 -ctv f16 \
    --reasoning-budget 9000 --reasoning-budget-message "$MSG"
}
RUNS=("$TRAIN")
TODO=$(python3 scripts/build_sft.py "${RUNS[@]}" --unsolved) || exit 1
echo "round 1 (more repairs): ${TODO:-nothing to do}"
if [ -n "$TODO" ]; then
  part p4s-teach-repair "--samples 2 --attempts 5 --tasks $TODO" || exit 1
  RUNS+=("$(ls -d results/Ornith-fast__p4s-teach-repair/*/ | tail -1)")
  TODO=$(python3 scripts/build_sft.py "${RUNS[@]}" --unsolved) || exit 1
fi
echo "round 2 (reference shown): ${TODO:-nothing to do}"
if [ -n "$TODO" ]; then
  part p4s-teach-hint "--samples 4 --attempts 3 --hint --tasks $TODO" || exit 1
  RUNS+=("$(ls -d results/Ornith-fast__p4s-teach-hint/*/ | tail -1)")
fi
python3 scripts/build_sft.py "${RUNS[@]}" --out results/phase4/small/sft.jsonl
