#!/usr/bin/env bash

# Rail Fence cipher - encode and decode.
#
# Usage:
#   rail_fence_cipher.sh encode <rails> <message>
#   rail_fence_cipher.sh decode <rails> <ciphertext>
#
# Spaces are stripped from the message (matching the canonical example).

main() {
  local mode="$1"
  local rails="$2"
  local message="$3"

  # Strip spaces from the message.
  message="${message// /}"

  local n=${#message}
  local i row dir

  # Build the zig-zag sequence of rail indices for each character position.
  # seq[i] = the rail (row) that character i sits on.
  local -a seq=()
  if ((rails > 1)); then
    row=0
    dir=1
    for ((i = 0; i < n; i++)); do
      seq[i]=$row
      if ((row == 0)); then
        dir=1
      elif ((row == rails - 1)); then
        dir=-1
      fi
      row+=dir
    done
  else
    # A single rail means the message is unchanged.
    for ((i = 0; i < n; i++)); do
      seq[i]=0
    done
  fi

  if [[ "$mode" == "encode" ]]; then
    encode "$rails" "$message" "${seq[@]}"
  elif [[ "$mode" == "decode" ]]; then
    decode "$rails" "$message" "${seq[@]}"
  else
    echo "Unknown mode: $mode (use encode or decode)" >&2
    return 1
  fi
}

# Encode: group characters by their rail, then concatenate rails in order.
encode() {
  local rails="$1"
  local message="$2"
  shift 2
  local -a seq=("$@")

  local -a rows=()
  local i
  for ((i = 0; i < rails; i++)); do
    rows[i]=""
  done

  for ((i = 0; i < ${#message}; i++)); do
    rows[${seq[i]}]+="${message:i:1}"
  done

  local result=""
  for ((i = 0; i < rails; i++)); do
    result+="${rows[i]}"
  done
  printf '%s\n' "$result"
}

# Decode: determine each rail's length, fill rails from ciphertext,
# then read characters back out following the zig-zag sequence.
decode() {
  local rails="$1"
  local message="$2"
  shift 2
  local -a seq=("$@")

  local n=${#message}

  # Count how many characters belong to each rail.
  local -a rowlen=()
  local i
  for ((i = 0; i < rails; i++)); do
    rowlen[i]=0
  done
  for ((i = 0; i < n; i++)); do
    local r=${seq[i]}
    rowlen[$r]=$(( rowlen[$r] + 1 ))
  done

  # Split the ciphertext into rails.
  local -a rows=()
  local pos=0
  for ((i = 0; i < rails; i++)); do
    rows[i]="${message:pos:rowlen[i]}"
    pos=$(( pos + rowlen[i] ))
  done

  # Walk the zig-zag, pulling one character from each rail as we visit it.
  local -a idx=()
  for ((i = 0; i < rails; i++)); do
    idx[i]=0
  done

  local result=""
  for ((i = 0; i < n; i++)); do
    local r=${seq[i]}
    result+="${rows[r]:idx[r]:1}"
    idx[$r]=$(( idx[$r] + 1 ))
  done

  printf '%s\n' "$result"
}

# call main with all of the positional arguments
main "$@"
