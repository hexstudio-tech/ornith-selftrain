#!/bin/bash
# Phase 4 pilot (docs/PHASE4.md §8): 27 tasks (5 per code language + 1 MATH per subject, picked by hash of the id),
# 2 samples at a 6k budget and 2 at 12k on the SAME tasks: yield, mixed tasks, §7.1 survivors, useful yield per hour.
# ~11 h of GPU. Resume an interrupted half with: BENCH_ARGS="... --resume results/Ornith-fast__p4-pilot-6k/<dir>"
cd "$(dirname "$0")/../.."
if pgrep -f "llama-server|bench/run.py" >/dev/null; then echo "GPU busy (llama-server or bench running): not starting"; exit 1; fi
TASKS=python-pythagorean-triplet,python-simple-linked-list,python-meetup,python-relative-distance,python-bottle-song
TASKS+=,javascript-secret-handshake,javascript-complex-numbers,javascript-perfect-numbers,javascript-crypto-square,javascript-roman-numerals
TASKS+=,rust-clock,rust-dot-dsl,rust-anagram,rust-perfect-numbers,rust-pythagorean-triplet
TASKS+=,c-nucleotide-count,c-crypto-square,c-phone-number,c-sieve,c-high-scores
TASKS+=,math-precalculus-l3-12090,math-intermediate-algebra-l3-6686,math-algebra-l4-2326,math-prealgebra-l3-10689
TASKS+=,math-counting-and-probability-l5-3837,math-number-theory-l5-8458,math-geometry-l3-4889
MSG=$'\n\nTime is up. Stop thinking and write the final answer now.'
export TASKS_DIR=bench/phase4 BENCH_ARGS="--samples 2 --tasks $TASKS"
for B in 6000 12000; do
  scripts/run_config.sh p4-pilot-$((B / 1000))k -ctk f16 -ctv f16 --reasoning-budget $B --reasoning-budget-message "$MSG"
done
for B in 6k 12k; do
  echo "== $B"; python3 scripts/phase4_export.py results/Ornith-fast__p4-pilot-$B/*/ --out results/phase4/pilot-$B.jsonl
done
