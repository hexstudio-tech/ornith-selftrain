#!/bin/bash
# Phase 4, small experiment, steps 4-6 (docs/PHASE4S.md): train the LoRA locally, then the exam twice with it.
# Waits for teach.sh (unit ornith-teach) and the weights (unit ornith-download). Run it again to resume.
cd "$(dirname "$0")/../../.."
D=results/phase4/small
while systemctl --user is-active -q ornith-small || systemctl --user is-active -q ornith-teach || systemctl --user is-active -q ornith-download; do sleep 60; done
[ -s $D/sft.jsonl ] || { echo "no training data: run $D/teach.sh first"; exit 1; }
hf download ornith-ai/Ornith-1.5-35B-A3B --revision 10fbf86fed7ecee4a061f8b499a618f46001cac1 --local-dir ~/models/ornith-35b-hf >/dev/null || exit 1
export PYTORCH_ALLOC_CONF=expandable_segments:True
fit() { ~/ornith-train-env/bin/python -u scripts/train_lora_stream.py --data $D/sft.jsonl --out $D/lora "$@"; }
if [ ! -f $D/lora/lora.gguf ]; then
  mkdir -p $D/lora; MT=$(cat $D/lora/max_tokens 2>/dev/null || echo 14000)  # a resumed run must keep the same examples
  fit --max-tokens $MT || { [ ! -f $D/lora/state.pt ] && echo "first step failed, trying again with shorter examples" &&
    echo 8000 > $D/lora/max_tokens && fit --max-tokens 8000; } || exit 1
fi
MSG=$'\n\nTime is up. Stop thinking and write the final answer now.'
for r in a b; do
  L=p4s-lora-9k-$r; last=$(ls -d results/Ornith-fast__$L/*/ 2>/dev/null | tail -1); R=
  [ -f "${last}results.json" ] && R="--resume $last"
  BENCH_ARGS=$R scripts/run_config.sh $L -ncmoe 40 -ctk f16 -ctv f16 --reasoning-budget 9000 \
    --reasoning-budget-message "$MSG" --lora $D/lora/lora.gguf || exit 1
done
python3 scripts/phase3_stats.py results/Ornith-fast__p4s-exam-9k-*/*/ results/Ornith-fast__p4s-lora-9k-*/*/
