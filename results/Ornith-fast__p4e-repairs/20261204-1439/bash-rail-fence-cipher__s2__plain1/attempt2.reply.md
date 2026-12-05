I now understand the issue. The test invocation order is `<rails> <mode> <message>` (e.g. `./rail_fence_cipher.sh 2 encode "..."`), not `<mode> <rails> <message>`. That's why `$1` was the rails number (like `2`), which never matched `encode`/`decode`, triggering the usage error. This also explains why `test_zero_rails` and `test_negative_rails` pass — `0`/`-1` aren't valid modes so they hit the error branch (which those tests expect).

Let me fix the argument order in `main`.

path/rail_fence_cipher.sh
```bash
#!/usr/bin/env bash

# Rail Fence cipher: encode and decode.
#
# Encoding  : write the message in a zig-zag across `rails` rows, then read
#             off the rows in order.
# Decoding  : reconstruct the row lengths, fill the ciphertext into the rows,
#             then read back along the zig-zag.
#
# Usage:
#   rail_fence_cipher.sh <rails> encode <message>
#   rail_fence_cipher.sh <rails> decode <message>

# Emit the rail index for character position $1 given $2 rails.
# The rail index follows a zig-zag: 0,1,...,rails-1,rails-2,...,1,0,1,...
# with period 2*(rails-1).
_rail_index() {
    local i=$1 rails=$2
    local period=$(( 2 * (rails - 1) ))
    local m=$(( i % period ))
    if (( m < rails )); then
        printf '%s' "$m"
    else
        printf '%s' "$(( period - m ))"
    fi
}

encode() {
    local rails=$1 msg=$2
    local n=${#msg}
    (( rails < 2 )) && { printf '%s\n' "$msg"; return; }

    local result="" i r rail
    for (( r = 0; r < rails; r++ )); do
        for (( i = 0; i < n; i++ )); do
            if (( $( _rail_index "$i" "$rails" ) == r )); then
                result+="${msg:i:1}"
            fi
        done
    done
    printf '%s\n' "$result"
}

decode() {
    local rails=$1 msg=$2
    local n=${#msg}
    (( rails < 2 )) && { printf '%s\n' "$msg"; return; }

    # Count how many characters fall into each rail.
    local -a count=()
    for (( r = 0; r < rails; r++ )); do count[r]=0; done
    for (( i = 0; i < n; i++ )); do
        local rail
        rail=$(_rail_index "$i" "$rails")
        count[rail]=$(( count[rail] + 1 ))
    done

    # Split the ciphertext into the rails in order.
    local -a rails_data=()
    local pos=0 r
    for (( r = 0; r < rails; r++ )); do
        rails_data[r]="${msg:pos:count[r]}"
        pos=$(( pos + count[r] ))
    done

    # Walk the zig-zag again, pulling the next character from each rail.
    local -a idx=() out=""
    for (( r = 0; r < rails; r++ )); do idx[r]=0; done
    for (( i = 0; i < n; i++ )); do
        local rail
        rail=$(_rail_index "$i" "$rails")
        out+="${rails_data[rail]:idx[rail]:1}"
        idx[rail]=$(( idx[rail] + 1 ))
    done

    printf '%s\n' "$out"
}

main() {
    local rails=$1
    local cmd=$2
    local msg=$3

    case "$cmd" in
        encode) encode "$rails" "$msg" ;;
        decode) decode "$rails" "$msg" ;;
        *)
            echo "usage: $0 <rails> {encode|decode} <message>" >&2
            return 1
            ;;
    esac
}

main "$@"
```