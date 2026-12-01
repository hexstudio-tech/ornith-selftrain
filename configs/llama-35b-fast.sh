#!/bin/bash
# Recommended llama.cpp profile from phase 2 of ornith-selftrain (see docs/PHASE2.md).
# KV cache f16 + 12k reasoning budget + temp 0.6. For more speed: --reasoning-budget 6000.
# Adjust paths, port and -ncmoe (36 fits an 8 GB GPU) to your machine.
# Optional (phase 3, docs/PHASE3.md): STEER=1 adds the "deliver" control vector at scale 0.015 on layers 10-25:
# the model stops on its own more often (budget hits 64% -> 35%, ~18% faster), same pass@2 over 2 runs.
EXTRA=()
[ "${STEER:-0}" = 1 ] && EXTRA=(--control-vector-scaled "$(dirname "$0")/../results/phase3/vectors/deliver-mean-all.gguf:0.015"
                              --control-vector-layer-range 10 25)
~/llama.cpp/build/bin/llama-server \
  -m ~/models/ornith-35b/Ornith-1.5-35B-A3B-Q4_K_M.gguf \
  --alias Ornith-1.5-35B-A3B-fast \
  --host 127.0.0.1 --port 9002 \
  -ngl 99 \
  -ncmoe 36 \
  -c 49152 -np 1 \
  -fa on -ctk f16 -ctv f16 \
  -t 6 --jinja \
  --chat-template-file ~/ornith/ornith-35b-template.jinja \
  --temp 0.6 --top-p 0.95 --top-k 20 \
  --reasoning-budget 12000 \
  --reasoning-budget-message $'\n\nTime is up. Stop thinking and write the final answer now.' \
  "${EXTRA[@]}"
