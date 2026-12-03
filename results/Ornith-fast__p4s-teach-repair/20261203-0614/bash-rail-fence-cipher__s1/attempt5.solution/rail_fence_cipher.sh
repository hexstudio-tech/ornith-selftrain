#!/usr/bin/env bash

main() {
    if [[ $# -ne 3 ]]; then
        echo "usage: $0 <action> <rails> <message>" >&2
        return 1
    fi

    local action="" rails="" message=""
    local arg
    for arg in "$@"; do
        case "$arg" in
            encode|--encode|-e) action="encode" ;;
            decode|--decode|-d) action="decode" ;;
            -?[0-9]*) rails="$arg" ;;
            *) message="$arg" ;;
        esac
    done

    if [[ -z "$action" ]]; then
        echo "error: action must be 'encode' or 'decode'" >&2
        return 1
    fi

    if ! [[ "$rails" =~ ^[1-9][0-9]*$ ]]; then
        echo "error: rails must be a positive integer" >&2
        return 1
    fi

    msg="$message" awk -v rails="$rails" -v mode="$action" '
    BEGIN {
        msg = ENVIRON["msg"]
        n = length(msg)
        if (n == 0) { print ""; exit }

        # Build the zig-zag rail index for each character position.
        r = 0; d = 1
        for (i = 0; i < n; i++) {
            rail[i] = r
            if (rails > 1) {
                if (r == 0) d = 1
                else if (r == rails - 1) d = -1
            }
            r += d
        }

        if (mode == "encode") {
            # Read off by rows: for each rail, emit its characters in order.
            for (row = 0; row < rails; row++) {
                for (i = 0; i < n; i++) {
                    if (rail[i] == row) printf "%s", substr(msg, i + 1, 1)
                }
            }
            print ""
        } else {
            # Decrypt: count each rail length, then walk the zig-zag.
            for (i = 0; i < n; i++) len[rail[i]]++
            start[0] = 0
            for (row = 1; row < rails; row++) start[row] = start[row - 1] + len[row - 1]
            for (row = 0; row < rails; row++) ptr[row] = 0
            for (i = 0; i < n; i++) {
                row = rail[i]
                printf "%s", substr(msg, start[row] + ptr[row] + 1, 1)
                ptr[row]++
            }
            print ""
        }
    }
    '
}

main "$@"
