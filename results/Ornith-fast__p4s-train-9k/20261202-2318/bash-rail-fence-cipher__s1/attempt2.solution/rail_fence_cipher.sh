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

  # Build the zig-zag rail index for each character position, and count how
  # many characters belong to each rail (needed for decoding).
  local -a seq=()
  local -a rail_counts=()
  local idx current_rail direction

  for ((idx = 0; idx < rails; idx++)); do
    rail_counts[idx]=0
  done

  if ((rails > 1)); then
    current_rail=0
    direction=1
    for ((idx = 0; idx < n; idx++)); do
      seq[idx]=$current_rail
      rail_counts[$current_rail]=$(( rail_counts[$current_rail] + 1 ))
      if ((current_rail == 0)); then
        direction=1
      elif ((current_rail == rails - 1)); then
        direction=-1
      fi
      current_rail=$(( current_rail + direction ))
    done
  else
    # A single rail leaves the message unchanged.
    for ((idx = 0; idx < n; idx++)); do
      seq[idx]=0
    done
  fi

  if [[ "$mode" == "encode" ]]; then
    encode "$rails" "$message" "${seq[@]}"
  elif [[ "$mode" == "decode" ]]; then
    decode "$rails" "$message" "${seq[@]}" "${rail_counts[@]}"
  else
    echo "Unknown mode: $mode (use encode or decode)" >&2
    return 1
  fi
}

# Encode: group characters by rail, then concatenate rails in order.
encode() {
  local rails="$1"
  local message="$2"
  shift 2
  local -a seq=("$@")

  local -a rows=()
  local idx rail

  for ((idx = 0; idx < rails; idx++)); do
    rows[idx]=""
  done

  for ((idx = 0; idx < ${#message}; idx++)); do
    rail=${seq[idx]}
    rows[$rail]+="${message:idx:1}"
  done

  local result=""
  for ((idx = 0; idx < rails; idx++)); do
    result+="${rows[idx]}"
  done
  printf '%s\n' "$result"
}

# Decode: determine each rail's length, slice the ciphertext into rails, then
# read characters back out following the zig-zag sequence.
decode() {
  local rails="$1"
  local message="$2"
  shift 2
  local -a seq=("$@")
  local -a rail_counts=("$@")

  local n=${#message}

  # Split the ciphertext into rails based on per-rail lengths.
  local -a rows=()
  local pos=0 idx rail

  for ((idx = 0; idx < rails; idx++)); do
    rows[idx]="${message:pos:rail_counts[idx]}"
    pos=$(( pos + rail_counts[idx] ))
  done

  # Walk the zig-zag, pulling one character from each rail as we visit it.
  local -a positions=()
  for ((idx = 0; idx < rails; idx++)); do
    positions[idx]=0
  done

  local result=""
  for ((idx = 0; idx < n; idx++)); do
    rail=${seq[idx]}
    result+="${rows[rail]:positions[rail]:1}"
    positions[$rail]=$(( positions[$rail] + 1 ))
  done

  printf '%s\n' "$result"
}

# call main with all of the positional arguments
main "$@"
