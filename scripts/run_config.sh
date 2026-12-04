#!/usr/bin/env bash
# Phase 2: run the benchmark on one llama-server configuration, then stop the server.
# Usage: scripts/run_config.sh <label> [extra llama-server flags...]
#   scripts/run_config.sh budget12k --reasoning-budget 12000 --reasoning-budget-message "Time is up. Write the final files now."
# Env: BENCH (default bench/run.py; scripts/hint_repair.py takes the same args), TASKS_DIR (default bench/tasks), BENCH_ARGS (extra bench/run.py args, e.g. "--samples 4 --tasks a,b --resume DIR")
# NCMOE (default 36): a later -ncmoe flag can only raise it, llama.cpp adds the two up.
# Base flags = the "fast" profile of the phase-1 baseline; extra flags come last, so they override.
set -euo pipefail
cd "$(dirname "$0")/.."

LABEL=$1; shift
PORT=${PORT:-9102}
SERVER=${SERVER:-$HOME/llama.cpp/build/bin/llama-server}
MODEL=${MODEL:-$HOME/models/ornith-35b/Ornith-1.5-35B-A3B-Q4_K_M.gguf}
TEMPLATE=${TEMPLATE:-$HOME/ornith/ornith-35b-template.jinja}
BASE=(-m "$MODEL" --jinja --chat-template-file "$TEMPLATE" --host 127.0.0.1 --port "$PORT"
      -ngl 99 -ncmoe "${NCMOE:-36}" -c 49152 -np 1 -fa on -t 6 -ctk q4_0 -ctv q4_0 --temp 0.6 --top-p 0.95 --top-k 20
      --cache-ram 0)  # the default keeps up to 8 GB of old prompts in RAM: it got the server OOM-killed

LOG=$(mktemp -t "llama-$LABEL.XXXX.log")
"$SERVER" "${BASE[@]}" "$@" >"$LOG" 2>&1 &
PID=$!
trap 'kill $PID 2>/dev/null; wait $PID 2>/dev/null || true' EXIT

for _ in $(seq 300); do  # model load from SSD can take a few minutes
  curl -sf "http://127.0.0.1:$PORT/health" >/dev/null && break
  kill -0 $PID 2>/dev/null || { echo "llama-server died, log: $LOG"; tail -20 "$LOG"; exit 1; }
  sleep 2
done

if [ "${RUN:-bench}" = probe ]; then  # phase 3, stage A: cheap prompt-only probe + perplexity, no generation
  # extra flags here must be common ones (-ncmoe, -ctk, --control-vector*): they go to llama-perplexity too
  python3 -u scripts/phase3_probe.py --base-url "http://127.0.0.1:$PORT" --label "$LABEL" ${PROBE_POINTS:+--points "$PROBE_POINTS"}
  kill $PID; wait $PID 2>/dev/null || true
  "$(dirname "$SERVER")/llama-perplexity" -m "$MODEL" -ngl 99 -ncmoe 36 -fa on -t 6 -c 2048 --chunks 8 \
    -f results/phase3/ppl.txt "$@" >"results/phase3/probe/$LABEL.ppl.log" 2>&1
  grep "Final estimate" "results/phase3/probe/$LABEL.ppl.log"
  exit
fi
python3 -u "${BENCH:-bench/run.py}" --base-url "http://127.0.0.1:$PORT/v1" --model "Ornith-fast__$LABEL" \
  --tasks-dir "${TASKS_DIR:-bench/tasks}" ${BENCH_ARGS:-} \
  --server-note "fast profile (Q4_K_M, -ncmoe ${NCMOE:-36}, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20; later flags win) + overrides: ${*:-none}"
