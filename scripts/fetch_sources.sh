#!/usr/bin/env bash
# Phase 4: local mirror of every task source, pinned, in sources/ (not committed: ~105 MB of third-party files).
# Re-running it restores exactly the same files if sources/ is lost.
set -euo pipefail
cd "$(dirname "$0")/../sources" 2>/dev/null || { mkdir -p "$(dirname "$0")/../sources"; cd "$(dirname "$0")/../sources"; }
repo() {  # dir url sha
  [ -d "$1/.git" ] || { git init -q "$1"; git -C "$1" remote add origin "$2"; }
  git -C "$1" fetch -q --depth 1 origin "$3" && git -C "$1" checkout -q FETCH_HEAD
  [ "$(git -C "$1" rev-parse HEAD)" = "$3" ] && echo "ok $1 $3"
}
repo polyglot-benchmark  https://github.com/Aider-AI/polyglot-benchmark.git 7e0611e77b54e2dea774cdc0aa00cf9f7ed6144f
repo exercism-python     https://github.com/exercism/python.git            479f11b44b02337b0413e805b948491c2179615a
repo exercism-javascript https://github.com/exercism/javascript.git        e9f371a689e9393d0903b944da8a2d3deb4a7841
repo exercism-rust       https://github.com/exercism/rust.git              3ecbfa8c936c1dc4e2621acf5582617244482b8b
repo exercism-c          https://github.com/exercism/c.git                 fd2897b353504d778f308a88ab0244f8ede8e582
repo exercism-bash       https://github.com/exercism/bash.git               c8fd547f086abe427be79a9afbb2f059518775c2
SHA=21a5633873b6a120296cce3e2df9d5550074f4a3  # EleutherAI/hendrycks_math (MATH, MIT)
for s in algebra counting_and_probability geometry intermediate_algebra number_theory prealgebra precalculus; do
  for sp in train test; do
    f=hendrycks-math/$s/$sp-00000-of-00001.parquet
    [ -s "$f" ] || { mkdir -p "$(dirname "$f")"; curl -sfL -o "$f" "https://huggingface.co/datasets/EleutherAI/hendrycks_math/resolve/$SHA/${f#hendrycks-math/}"; }
  done
done
echo "$SHA" > hendrycks-math/REVISION && echo "ok hendrycks-math $SHA"
