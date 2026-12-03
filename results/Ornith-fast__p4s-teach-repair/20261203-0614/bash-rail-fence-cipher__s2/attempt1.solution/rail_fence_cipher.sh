#!/usr/bin/env bash

# Rail Fence cipher: encode/decode.
#
# Usage:
#   rail_fence_cipher.sh encode <rails> <message>
#   rail_fence_cipher.sh decode <rails> <ciphertext>

set -euo pipefail

# Print the rail (0-based) that character at absolute index $1 occupies,
# given $2 rails.  Period of the zig-zag is 2*(rails-1).
rail_index() {
    local i=$1 rails=$2 period=$(( 2 * (rails - 1) ))
    local p=$(( i % period ))
    if (( p < rails )); then
        printf '%d' "$p"
    else
        printf '%d' "$(( period - p ))"
    fi
}

# Encode: zig-zag the message across rails, read rows off.
encode() {
    local rails=$1 msg=$2
    local n=${#msg}
    (( rails >= 2 )) || { printf '%s\n' "$msg"; return; }

    local out="" rail ch
    for (( rail = 0; rail < rails; rail++ )); do
        for (( i = 0; i < n; i++ )); do
            if (( $(rail_index "$i" "$rails") == rail )); then
                ch=${msg:i:1}
                out+="$ch"
            fi
        done
    done
    printf '%s\n' "$out"
}

# Decode: reconstruct the rail lengths, then read characters along the zig-zag.
decode() {
    local rails=$1 ct=$2
    local n=${#ct}
    (( rails >= 2 )) || { printf '%s\n' "$ct"; return; }

    # Count how many characters belong to each rail.
    local -a counts=()
    local rail
    for (( rail = 0; rail < rails; rail++ )); do
        counts[rail]=0
    done
    local i
    for (( i = 0; i < n; i++ )); do
        rail=$(rail_index "$i" "$rails")
        counts[rail]=$(( counts[rail] + 1 ))
    done

    # Split the ciphertext into per-rail strings.
    local -a rows=()
    local start=0
    for (( rail = 0; rail < rails; rail++ )); do
        rows[rail]=${ct:start:counts[rail]}
        start=$(( start + counts[rail] ))
    done

    # Walk the zig-zag, pulling the next character from each rail.
    local -a pos=()
    for (( rail = 0; rail < rails; rail++ )); do
        pos[rail]=0
    done

    local out="" r
    for (( i = 0; i < n; i++ )); do
        rail=$(rail_index "$i" "$rails")
        r=${rows[rail]:pos[rail]:1}
        out+="$r"
        pos[rail]=$(( pos[rail] + 1 ))
    done
    printf '%s\n' "$out"
}

main() {
    local mode=$1 rails=$2 message=$3
    case "$mode" in
        encode) encode "$rails" "$message" ;;
        decode) decode "$rails" "$message" ;;
        *)
            echo "usage: $0 <encode|decode> <rails> <message>" >&2
            exit 1
            ;;
    esac
}

main "$@"
