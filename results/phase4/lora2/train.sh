#!/bin/bash
# Phase 4, LoRA 2, step C (docs/PHASE4E.md §3): same recipe as LoRA 1 (results/phase4/small/train.sh) on sft.jsonl:
# the 42 examples of LoRA 1 + repairs of the model's own errors + the 43 new Rust tasks. Run it again to resume.
cd "$(dirname "$0")/../../.."
D=results/phase4/lora2
[ -s $D/sft.jsonl ] || { echo "no training data: run $D/collect.sh first"; exit 1; }
export PYTORCH_ALLOC_CONF=expandable_segments:True
mkdir -p $D/lora
~/ornith-train-env/bin/python -u scripts/train_lora_stream.py --data $D/sft.jsonl --out $D/lora --max-tokens 14000
