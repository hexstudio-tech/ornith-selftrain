#!/usr/bin/env bash
# Phase 2: run the benchmark on one llama-server configuration, then stop the server.
# Usage: scripts/run_config.sh <label> [extra llama-server flags...]
#   scripts/run_config.sh budget12k --reasoning-budget 12000 --reasoning-budget-message "Time is up. Write the final files now."
# Base flags = the "fast" profile of the phase-1 baseline; extra flags come last, so they override.
set -euo pipefail
cd "$(dirname "$0")/.."

LABEL=$1; shift
PORT=${PORT:-9102}
SERVER=${SERVER:-$HOME/llama.cpp/build/bin/llama-server}
MODEL=${MODEL:-$HOME/models/ornith-35b/Ornith-1.5-35B-A3B-Q4_K_M.gguf}
TEMPLATE=${TEMPLATE:-$HOME/ornith/ornith-35b-template.jinja}
BASE=(-m "$MODEL" --jinja --chat-template-file "$TEMPLATE" --host 127.0.0.1 --port "$PORT"
      -ngl 99 -ncmoe 36 -c 49152 -np 1 -fa on -t 6 -ctk q4_0 -ctv q4_0 --temp 0.6 --top-p 0.95 --top-k 20)

LOG=$(mktemp -t "llama-$LABEL.XXXX.log")
"$SERVER" "${BASE[@]}" "$@" >"$LOG" 2>&1 &
PID=$!
trap 'kill $PID 2>/dev/null; wait $PID 2>/dev/null || true' EXIT

for _ in $(seq 300); do  # model load from SSD can take a few minutes
  curl -sf "http://127.0.0.1:$PORT/health" >/dev/null && break
  kill -0 $PID 2>/dev/null || { echo "llama-server died, log: $LOG"; tail -20 "$LOG"; exit 1; }
  sleep 2
done

python3 -u bench/run.py --base-url "http://127.0.0.1:$PORT/v1" --model "Ornith-fast__$LABEL" \
  --server-note "fast profile (Q4_K_M, -ncmoe 36, ctx 49152, KV q4_0, temp 0.6, top-p 0.95, top-k 20) + overrides: ${*:-none}"
