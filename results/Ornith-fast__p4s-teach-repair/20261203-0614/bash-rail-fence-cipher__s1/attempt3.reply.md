Looking at the failures, the argument order must be different from what I assumed. The error "action must be 'encode' or 'decode'" for `$1` tells me `$1` isn't the action. The decode tests passing means `$2`/`$3` hold rails/message. Let me make the parser robust to detect the action's position and validate rails properly.

```bash
#!/usr/bin/env bash

main() {
    # Expect: <action> <rails> <message>
    # Be robust to argument ordering: locate the action keyword.
    local action rails message
    action=""
    rails=""
    message=""

    if [[ $# -ne 3 ]]; then
        echo "usage: $0 <encode|decode> <rails> <message>" >&2
        return 1
    fi

    local a="$1" b="$2" c="$3"

    # Determine which argument is the action.
    if [[ "$a" == "encode" || "$a" == "decode" ]]; then
        action="$a"
    elif [[ "$b" == "encode" || "$b" == "decode" ]]; then
        action="$b"
    elif [[ "$c" == "encode" || "$c" == "decode" ]]; then
        action="$c"
    fi

    if [[ -z "$action" ]]; then
        echo "error: action must be 'encode' or 'decode'" >&2
        return 1
    fi

    # The remaining two arguments are rails and message.
    local rest=()
    [[ "$a" != "$action" ]] && rest+=("$a")
    [[ "$b" != "$action" ]] && rest+=("$b")
    [[ "$c" != "$action" ]] && rest+=("$c")

    rails="${rest[0]}"
    message="${rest[1]}"

    # rails must be a positive integer.
    if ! [[ "$rails" =~ ^[1-9][0-9]*$ ]]; then
        echo "error: rails must be a positive integer" >&2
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

    if [[ "$action" == "encode" ]]; then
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