#!/usr/bin/env bash

if [ -n "${TODO_FILE:-}" ]; then
    FILE="$TODO_FILE"
else
    FILE="todo.txt"
fi

usage() {
    cat >&2 <<'EOF'
usage: todo.sh add WORD...
usage: todo.sh list [--all]
usage: todo.sh done ID...
usage: todo.sh rm ID...
usage: todo.sh clear
EOF
    exit 2
}

if [ $# -lt 1 ]; then
    usage
fi

cmd="$1"
shift

case "$cmd" in
    add)
        text=""
        for w in "$@"; do
            if [ -z "$text" ]; then
                text="$w"
            else
                text="$text $w"
            fi
        done
        text="${text//$'\t'/ }"
        text="${text//$'\n'/ }"
        text="${text#"${text%%[! ]*}"}"
        text="${text%"${text##*[! ]}"}"
        if [ -z "$text" ]; then
            echo "todo: empty text" >&2
            exit 1
        fi
        max_id=0
        if [ -f "$FILE" ]; then
            while IFS= read -r line || [ -n "$line" ]; do
                [ -z "$line" ] && continue
                id="${line%%$'\t'*}"
                if [[ "$id" =~ ^[1-9][0-9]*$ ]] && [ "$id" -gt "$max_id" ]; then
                    max_id="$id"
                fi
            done < "$FILE"
        fi
        new_id=$((max_id + 1))
        printf '%s\t%s\t%s\n' "$new_id" "open" "$text" >> "$FILE"
        echo "added $new_id"
        ;;

    list)
        show_all=0
        for a in "$@"; do
            if [ "$a" = "--all" ]; then
                show_all=1
            else
                usage
            fi
        done
        if [ -f "$FILE" ]; then
            while IFS= read -r line || [ -n "$line" ]; do
                [ -z "$line" ] && continue
                id="${line%%$'\t'*}"
                rest="${line#*$'\t'}"
                state="${rest%%$'\t'*}"
                text="${rest#*$'\t'}"
                if [ "$state" = "done" ]; then
                    [ "$show_all" = 0 ] && continue
                    mark="x"
                else
                    mark=" "
                fi
                printf '%s. [%s] %s\n' "$id" "$mark" "$text"
            done < "$FILE"
        fi
        ;;

    done)
        if [ $# -eq 0 ]; then
            usage
        fi
        declare -A present
        if [ -f "$FILE" ]; then
            while IFS= read -r line || [ -n "$line" ]; do
                [ -z "$line" ] && continue
                present["${line%%$'\t'*}"]=1
            done < "$FILE"
        fi
        for id in "$@"; do
            if [[ ! "$id" =~ ^[1-9][0-9]*$ ]]; then
                echo "todo: bad id $id" >&2
                exit 1
            fi
            if [ -z "${present[$id]+x}" ]; then
                echo "todo: no task $id" >&2
                exit 1
            fi
        done
        if [ -f "$FILE" ]; then
            while IFS= read -r line || [ -n "$line" ]; do
                [ -z "$line" ] && continue
                id="${line%%$'\t'*}"
                rest="${line#*$'\t'}"
                state="${rest%%$'\t'*}"
                text="${rest#*$'\t'}"
                for given in "$@"; do
                    if [ "$id" = "$given" ]; then
                        state="done"
                        break
                    fi
                done
                printf '%s\t%s\t%s\n' "$id" "$state" "$text"
            done < "$FILE" > "$FILE.tmp"
            mv "$FILE.tmp" "$FILE"
        fi
        ;;

    rm)
        if [ $# -eq 0 ]; then
            usage
        fi
        declare -A present
        if [ -f "$FILE" ]; then
            while IFS= read -r line || [ -n "$line" ]; do
                [ -z "$line" ] && continue
                present["${line%%$'\t'*}"]=1
            done < "$FILE"
        fi
        for id in "$@"; do
            if [[ ! "$id" =~ ^[1-9][0-9]*$ ]]; then
                echo "todo: bad id $id" >&2
                exit 1
            fi
            if [ -z "${present[$id]+x}" ]; then
                echo "todo: no task $id" >&2
                exit 1
            fi
        done
        declare -A rm_set
        for id in "$@"; do rm_set[$id]=1; done
        if [ -f "$FILE" ]; then
            while IFS= read -r line || [ -n "$line" ]; do
                [ -z "$line" ] && continue
                id="${line%%$'\t'*}"
                [ -n "${rm_set[$id]:-}" ] && continue
                printf '%s\n' "$line"
            done < "$FILE" > "$FILE.tmp"
            mv "$FILE.tmp" "$FILE"
        fi
        ;;

    clear)
        if [ $# -gt 0 ]; then
            usage
        fi
        count=0
        if [ -f "$FILE" ]; then
            while IFS= read -r line || [ -n "$line" ]; do
                [ -z "$line" ] && continue
                rest="${line#*$'\t'}"
                state="${rest%%$'\t'*}"
                if [ "$state" = "done" ]; then
                    count=$((count + 1))
                    continue
                fi
                printf '%s\n' "$line"
            done < "$FILE" > "$FILE.tmp"
            mv "$FILE.tmp" "$FILE"
        fi
        echo "removed $count"
        ;;

    *)
        usage
        ;;
esac
