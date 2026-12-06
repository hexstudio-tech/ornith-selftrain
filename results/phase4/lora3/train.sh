#!/bin/bash
# Phase 4, LoRA 3 (docs/PHASE4F.md §5): waits for collect.sh (unit ornith-lora3-collect), builds the data with
# build_sft.py --concise (no budget cut, no loops, fewest doubts; 2 per task), trains a new LoRA from the base model with
# the recipe of LoRA 1 and 2, then measures it on bench/exam3 against the base, alternating, 2 runs each.
# Run it again to resume (training resumes from state.pt, measuring from the last finished task).
cd "$(dirname "$0")/../../.."
while systemctl --user is-active -q ornith-lora3-collect; do sleep 60; done
D=results/phase4/lora3
# a stage that never started (collection died) is skipped, so training still runs on what was collected
ls results/Ornith-fast__p4l3-*/*/results.json >/dev/null 2>&1 || { echo "no collection: run $D/collect.sh"; exit 1; }
if [ ! -s $D/sft.jsonl ]; then
  python3 scripts/build_sft.py $(for st in rust new other; do ls -d results/Ornith-fast__p4l3-$st/*/ 2>/dev/null | tail -1; done) \
    --concise --per-task 2 --out $D/sft.jsonl > $D/sft.log || exit 1
fi
head -1 $D/sft.log
export PYTORCH_ALLOC_CONF=expandable_segments:True
mkdir -p $D/lora
awk '/^step /{split($2, s, "/")} END{exit !(s[1] > 0 && s[1] == s[2])}' $D/train.log 2>/dev/null ||
  ~/ornith-train-env/bin/python -u scripts/train_lora_stream.py --data $D/sft.jsonl --out $D/lora --max-tokens 14000 \
    >> $D/train.log 2>&1 || exit 1
for r in a b; do
  RUNS=$r SETS=exam3 scripts/measure.sh lora3 $D/lora/lora.gguf || exit 1
  RUNS=$r SETS=exam3 scripts/measure.sh base2 || exit 1
done
python3 scripts/reasoning_stats.py $(ls -d results/Ornith-fast__p4m-{lora3,base2}-exam3-*/*/) > $D/compare.md
