#!/bin/bash
# Phase 4, LoRA 3, data (docs/PHASE4F.md §5): training tasks with a tight reasoning budget (4000 tokens, not 9000), base
# model, 2 attempts. build_sft.py --concise then keeps only passes the budget did not cut, without loops, fewest doubts.
#   results/phase4/lora3/collect.sh STAGE...   stages: rust (54 tasks, 2 samples), other (Python, JS, Bash, 1 sample),
#                                              new (bench/phase4 rust tasks listed in new-tasks.txt, 3 samples)
# Labels p4l3-STAGE; run it again to resume. $D/ncmoe (if present) overrides NCMOE=33. Needs llama-35b.service stopped.
cd "$(dirname "$0")/../../.."
systemctl --user is-active -q llama-35b.service && { echo "llama-35b.service is running: stop it first"; exit 1; }
D=results/phase4/lora3
for st in "$@"; do
  case $st in
    rust) T=$(ls bench/phase4 | grep '^rust-' | grep -vxFf $D/new-tasks.txt 2>/dev/null | paste -sd,) S=2 ;;
    other) T=$(ls bench/phase4 | grep -E '^(python|javascript|bash)-' | paste -sd,) S=1 ;;
    new) T=$(paste -sd, $D/new-tasks.txt) S=3 ;;
    *) echo "unknown stage $st"; exit 1 ;;
  esac
  L=p4l3-$st; last=$(ls -d results/Ornith-fast__$L/*/ 2>/dev/null | tail -1); R=
  [ -f "${last}results.json" ] && R="--resume $last"
  TASKS_DIR=bench/phase4 BENCH_ARGS="--samples $S --tasks $T $R" NCMOE=$(cat $D/ncmoe 2>/dev/null || echo 33) scripts/run_config.sh $L -ctk f16 -ctv f16 \
    --reasoning-budget 4000 --reasoning-budget-message $'\n\nTime is up. Stop thinking and write the final answer now.' || exit 1
done
