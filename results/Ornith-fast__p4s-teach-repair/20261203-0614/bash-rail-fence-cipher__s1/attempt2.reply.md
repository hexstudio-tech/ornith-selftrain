Looking at the failures, I can identify two issues:

1. **Error handling**: Tests 10-12 expect the script to *fail* (non-zero exit) when given no options, zero rails, or negative rails.
2. **Encoding output**: The encryption results are wrong, which suggests the argument order is different than I assumed.

Let me analyze the argument order. The test `test_encode_encode_with_two_rails` expects `XXXXXXXXXOOOOOOOOO` from message `XOXOXOXOXOXOXOXOXO` with 2 rails. My output `XOOXXOOXXOOXXOOXXO` suggests the rails and message arguments were swapped (my code treated the message string as the rail count).

Let me fix both the argument parsing and error handling:

```bash
#!/usr/bin/env bash

main() {
    # Validate arguments: expect <action> <rails> <message>
    if [[ $# -ne 3 ]]; then
        echo "usage: $0 <encode|decode> <rails> <message>" >&2
        return 1
    fi

    local mode="$1"
    local rails="$2"
    local message="$3"

    # rails must be a positive integer
    if ! [[ "$rails" =~ ^[1-9][0-9]*$ ]]; then
        echo "error: rails must be a positive integer" >&2
        return 1
    fi

    # action must be encode or decode
    if [[ "$mode" != "encode" && "$mode" != "decode" ]]; then
        echo "error: action must be 'encode' or 'decode'" >&2
        return 1
    fi

    local n=${#message}

    # Build the zig-zag rail index for each character position.
    local -a rail_indices
    local rail=0
    local direction=1
    local i
    for ((i = 0; i < n; i++)); do
        rail_indices[i]=$rail
        if (( rails > 1 )); then
            if (( rail == 0 )); then
                direction=1
            elif (( rail == rails - 1 )); then
                direction=-1
            fi
        fi
        rail=$((rail + direction))
    done

    if [[ "$mode" == "encode" ]]; then
        local result=""
        local r
        for ((r = 0; r < rails; r++)); do
            for ((i = 0; i < n; i++)); do
                if (( rail_indices[i] == r )); then
                    result+="${message:i:1}"
                fi
            done
        done
        printf '%s\n' "$result"
    else
        # Decrypt: determine the length of each rail.
        local -a rail_lengths
        for ((r = 0; r < rails; r++)); do
            rail_lengths[r]=0
        done
        for ((i = 0; i < n; i++)); do
            local ri=${rail_indices[i]}
            rail_lengths[ri]=$((rail_lengths[ri] + 1))
        done

        # Split the ciphertext into consecutive rail segments.
        local -a rail_chars
        local pos=0
        for ((r = 0; r < rails; r++)); do
            local len=${rail_lengths[r]}
            rail_chars[r]="${message:pos:len}"
            pos=$((pos + len))
        done

        # Walk the zig-zag, pulling the next character from each rail.
        local -a rail_pointers
        for ((r = 0; r < rails; r++)); do
            rail_pointers[r]=0
        done
        local result=""
        for ((i = 0; i < n; i++)); do
            local r=${rail_indices[i]}
            local p=${rail_pointers[r]}
            result+="${rail_chars[r]:p:1}"
            rail_pointers[r]=$((p + 1))
        done
        printf '%s\n' "$result"
    fi
}

main "$@"
```