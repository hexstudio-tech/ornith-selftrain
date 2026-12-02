#!/bin/bash
# Phase 3b, stage A: probe P(hesitation) after vs before the solution was complete, + perplexity, for each weight edit
cd "$(dirname "$0")/../.."
export PROBE_POINTS=results/phase3b/probe-3b.jsonl RUN=probe
A=results/phase3b/adapters
p() { scripts/run_config.sh "$@"; }
p 3b-base -ncmoe 40
p 3b-sel39-a1 -ncmoe 40 --lora-scaled $A/top-selective-L39.gguf:1
p 3b-sel39-a2 -ncmoe 40 --lora-scaled $A/top-selective-L39.gguf:2
p 3b-post39-a1 -ncmoe 40 --lora-scaled $A/top-post-L39.gguf:1
p 3b-sel27-a1 -ncmoe 40 --lora-scaled $A/top-selective-L27.gguf:1
p 3b-random39-a1 -ncmoe 40 --lora-scaled $A/random-L39.gguf:1
p 3b-randdir39-a1 -ncmoe 40 --lora-scaled $A/top-selective-randdir-L39.gguf:1
python3 scripts/phase3_probe.py --summary-3b
