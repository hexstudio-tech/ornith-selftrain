#!/bin/bash
# Phase 4, step D (docs/PHASE4E.md §3): one model on every benchmark, 2 runs each, same config for every model.
#   scripts/measure.sh NAME [LORA.gguf]      e.g. scripts/measure.sh lora2 results/phase4/lora2/lora/lora.gguf
#   scripts/measure.sh base                  the model without LoRA
# SETS (default all): exam (bench/tasks, 18), exam2 (8), exam3 (20), heldout (its 11 Rust tasks).
#   SETS=exam3 scripts/measure.sh NAME ...   only the 20 new tasks
#   RUNS=a scripts/measure.sh NAME ...       one run only (default: a b)
#   ONLY=id,id SETS=exam3 ...                only these tasks of the set
# Labels: p4m-NAME-SET-RUN, run a on every set before run b; the same labels for any SETS, so runs add up. Run it again to resume. Needs llama-35b.service stopped.
cd "$(dirname "$0")/.."
NAME=${1:?usage: scripts/measure.sh NAME [LORA.gguf]} LORA=${2:-}
[ -z "$LORA" ] || [ -s "$LORA" ] || { echo "no LoRA file: $LORA"; exit 1; }
systemctl --user is-active -q llama-35b.service && { echo "llama-35b.service is running: stop it first"; exit 1; }
MSG=$'\n\nTime is up. Stop thinking and write the final answer now.'
for r in ${RUNS:-a b}; do
  for set in ${SETS:-exam exam2 exam3 heldout}; do
    case $set in
      exam) DIR=bench/tasks X= ;;
      heldout) DIR=bench/heldout X="--tasks $(ls bench/heldout | grep '^rust-' | paste -sd,)" ;;
      *) DIR=bench/$set X=${ONLY:+--tasks $ONLY} ;;
    esac
    L=p4m-$NAME-$set-$r; last=$(ls -d results/Ornith-fast__$L/*/ 2>/dev/null | tail -1); R=
    [ -f "${last}results.json" ] && R="--resume $last"
    TASKS_DIR=$DIR BENCH_ARGS="$X $R" NCMOE=33 scripts/run_config.sh "$L" -ctk f16 -ctv f16 --reasoning-budget 9000 \
      --reasoning-budget-message "$MSG" ${LORA:+--lora "$LORA"} || exit 1
  done
done
