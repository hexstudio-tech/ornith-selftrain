Looking at this task, I need to implement a to-do list script with careful handling of:
- File location via `$TODO_FILE`
- Exact text storage (no shell interpretation of `%`, `\`, `*`, `-n`, etc.)
- ID validation (no leading zeros, ≥1)
- Atomic file writes
- Proper error/exit codes

Let me write the complete implementation.

todo.sh
```bash
#!/usr/bin/env bash

# to-do list kept in $TODO_FILE or ./todo.txt

if [ -n "${TODO_FILE:-}" ]; then
    FILE="$TODO_FILE"
else
    FILE="todo.txt"
fi

# Report an error to stderr and exit 1
err() {
    printf '%s\n' "$1" >&2
    exit 1
}

# Print usage to stderr and exit 2
usage() {
    printf 'Usage: todo.sh COMMAND [ARGS]\n' >&2
    printf '  add WORD...        add a new task\n' >&2
    printf '  list [--all]       list tasks\n' >&2
    printf '  done ID...         mark tasks done\n' >&2
    printf '  rm ID...           remove tasks\n' >&2
    printf '  clear              remove done tasks\n' >&2
    exit 2
}

# Return 0 if $1 is a valid id: whole number, no leading zeros, >= 1
is_valid_id() {
    case "$1" in
        [1-9]*)
            case "$1" in
                *[!0-9]*) return 1 ;;
            esac
            return 0
            ;;
    esac
    return 1
}

# Read one task line (ID<TAB>STATE<TAB>TEXT) into id, state, text
# Returns 0 if a line was read, non-zero at EOF
read_task() {
    IFS=$'\t' read -r id state text
}

cmd="${1:-}"
if [ "$#" -gt 0 ]; then
    shift
fi

case "$cmd" in
    add)
        if [ "$#" -eq 0 ]; then
            usage
        fi
        # Join words with single spaces; tabs/newlines become spaces; trim ends
        text="$*"
        text="${text//$'\t'/ }"
        text="${text//$'\n'/ }"
        text="${text#"${text%%[![:space:]]*}"}"
        text="${text%"${text##*[![:space:]]}"}"
        if [ -z "$text" ]; then
            err "todo: empty text"
        fi
        # Find largest id
        max=0
        if [ -f "$FILE" ]; then
            while read_task; do
                case "$id" in
                    ''|*[!0-9]*) continue ;;
                esac
                if [ "$id" -gt "$max" ]; then
                    max="$id"
                fi
            done < "$FILE"
        fi
        newid=$((max + 1))
        printf '%s\t%s\t%s\n' "$newid" "open" "$text" >> "$FILE"
        printf 'added %s\n' "$newid"
        ;;

    list)
        all=0
        while [ "$#" -gt 0 ]; do
            case "$1" in
                --all) all=1 ;;
                *) usage ;;
            esac
            shift
        done
        [ -f "$FILE" ] || exit 0
        while read_task; do
            [ -z "$id" ] && continue
            if [ "$state" = "done" ]; then
                printf '%s. [x] %s\n' "$id" "$text"
            else
                printf '%s. [ ] %s\n' "$id" "$text"
            fi
        done < "$FILE"
        ;;

    done)
        if [ "$#" -eq 0 ]; then
            usage
        fi
        declare -A present=()
        if [ -f "$FILE" ]; then
            while read_task; do
                [ -z "$id" ] && continue
                present["$id"]=1
            done < "$FILE"
        fi
        for want in "$@"; do
            if ! is_valid_id "$want"; then
                err "todo: bad id $want"
            fi
            if [ -z "${present[$want]:-}" ]; then
                err "todo: no task $want"
            fi
        done
        tmp="${FILE}.tmp.$$"
        : > "$tmp"
        while read_task; do
            [ -z "$id" ] && continue
            for want in "$@"; do
                if [ "$id" = "$want" ]; then
                    state="done"
                    break
                fi
            done
            printf '%s\t%s\t%s\n' "$id" "$state" "$text" >> "$tmp"
        done < "$FILE"
        mv "$tmp" "$FILE"
        ;;

    rm)
        if [ "$#" -eq 0 ]; then
            usage
        fi
        declare -A present=()
        if [ -f "$FILE" ]; then
            while read_task; do
                [ -z "$id" ] && continue
                present["$id"]=1
            done < "$FILE"
        fi
        for want in "$@"; do
            if ! is_valid_id "$want"; then
                err "todo: bad id $want"
            fi
            if [ -z "${present[$want]:-}" ]; then
                err "todo: no task $want"
            fi
        done
        tmp="${FILE}.tmp.$$"
        : > "$tmp"
        while read_task; do
            [ -z "$id" ] && continue
            skip=0
            for want in "$@"; do
                if [ "$id" = "$want" ]; then
                    skip=1
                    break
                fi
            done
            [ "$skip" -eq 0 ] && printf '%s\t%s\t%s\n' "$id" "$state" "$text" >> "$tmp"
        done < "$FILE"
        mv "$tmp" "$FILE"
        ;;

    clear)
        if [ "$#" -ne 0 ]; then
            usage
        fi
        count=0
        if [ -f "$FILE" ]; then
            tmp="${FILE}.tmp.$$"
            : > "$tmp"
            while read_task; do
                [ -z "$id" ] && continue
                if [ "$state" = "done" ]; then
                    count=$((count + 1))
                else
                    printf '%s\t%s\t%s\n' "$id" "$state" "$text" >> "$tmp"
                fi
            done < "$FILE"
            mv "$tmp" "$FILE"
        fi
        printf 'removed %s\n' "$count"
        ;;

    *)
        usage
        ;;
esac
```