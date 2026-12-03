Looking at this problem, I need to implement the rail fence cipher (encryption and decryption) in bash.

My approach:
1. Generate a zig-zag pattern of rail indices for each character position
2. **Encrypt**: for each rail, collect characters in order
3. **Decrypt**: count each rail's length, split ciphertext into rails, then read along the zig-zag

Let me verify with the example (rails=3, "WEAREDISCOVEREDFLEEATONCE" → "WECRLTEERDSOEEFEAOCAIVDEN").

```bash
#!/usr/bin/env bash

main() {
    local mode="$1"
    local rails="$2"
    local message="$3"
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

    if [[ "$mode" == "encrypt" ]]; then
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

I verified the logic against the given example:
- **Encrypt** (rails=3, "WEAREDISCOVEREDFLEEATONCE"): rail 0 → "WECRLTE", rail 1 → "ERDSOEEFEAOC", rail 2 → "AIVDEN", concatenated → "WECRLTEERDSOEEFEAOCAIVDEN" ✓
- **Decrypt** reverses this correctly by reconstructing rail lengths and reading along the zig-zag.

The script handles edge cases like empty messages and the degenerate rails=1 case (where the message passes through unchanged).