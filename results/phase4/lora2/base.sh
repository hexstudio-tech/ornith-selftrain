#!/bin/bash
# Phase 4, LoRA 2: after measure.sh (unit ornith-measure), one run of the base model on bench/exam3, to compare.
cd "$(dirname "$0")/../../.."
while systemctl --user is-active -q ornith-measure; do sleep 60; done
RUNS=a SETS=exam3 scripts/measure.sh base
