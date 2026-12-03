Looking at this task, I need to implement the rail fence cipher (encode and decode) in bash.

Let me analyze the algorithm:
- **Encode**: Generate a zig-zag pattern of rail indices, then read characters rail-by-rail.
- **Decode**: Determine how many characters belong to each rail, slice the ciphertext into rails, then walk the zig-zag to reconstruct.

Let me verify with the example: rails=3, "WEAREDISCOVEREDFLEEATONCE" → rail 0 gets positions 0,4,8...=WECRLTE, rail 1 gets ERDSOEEFEAOC, rail 2 gets AIVDEN → "WECRLTEERDSOEEFEAOCAIVDEN" ✓

```bash
#!/usr/bin/env bash

# Generate zig-zag rail index for each character position.
# Prints one rail index per line.
rail_indices() {
    local rails=$1
    local len=$2
    local rail=0 dir=1 i
    if ((rails <= 1)); then
        for ((i = 0; i < len; i++)); do
            printf '0\n'
        done
        return
    fi
    for ((i = 0; i < len; i++)); do
        printf '%s\n' "$rail"
        if ((rail == rails - 1)); then
            dir=-1
        elif ((rail == 0)); then
            dir=1
        fi
        rail=$((rail + dir))
    done
}

encode() {
    local rails=$1
    local message=$2
    local len=${#message}
    local -a idx
    mapfile -t idx < <(rail_indices "$rails" "$len")

    local result="" r i
    for ((r = 0; r < rails; r++)); do
        for ((i = 0; i < len; i++)); do
            ((idx[i] == r)) && result+="${message:i:1}"
        done
    done
    printf '%s\n' "$result"
}

decode() {
    local rails=$1
    local message=$2
    local len=${#message}
    local -a idx
    mapfile -t idx < <(rail_indices "$rails" "$len")

    # Count how many characters each rail holds.
    local -a lengths=()
    for ((r = 0; r < rails; r++)); do lengths[r]=0; done
    for ((i = 0; i < len; i++)); do
        lengths[idx[i]]=$((lengths[idx[i]] + 1))
    done

    # Slice the ciphertext into the individual rails.
    local -a rail_chars=()
    local pos=0 r
    for ((r = 0; r < rails; r++)); do
        rail_chars[r]="${message:pos:lengths[r]}"
        pos=$((pos + lengths[r]))
    done

    # Walk the zig-zag, pulling one char from each rail in turn.
    local -a cur=()
    for ((r = 0; r < rails; r++)); do cur[r]=0; done
    local result=""
    for ((i = 0; i < len; i++)); do
        r=${idx[i]}
        result+="${rail_chars[r]:${cur[r]}:1}"
        cur[r]=$((cur[r] + 1))
    done
    printf '%s\n' "$result"
}

main() {
    local mode=$1
    local rails=$2
    local message=$3
    case "$mode" in
        encode) encode "$rails" "$message" ;;
        decode) decode "$rails" "$message" ;;
    esac
}

main "$@"
```